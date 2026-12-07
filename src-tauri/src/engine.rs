// SlaxxCOPY – copy engine: write, read and verify in blocks, with progress for the block grids.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later

use serde::Serialize;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Number of cells in each block grid (10 × 10, one cell = 1 %).
pub const CELLS: u64 = 100;
/// Size of one transfer chunk. A multiple of every sector size in use (512 / 4096).
pub const CHUNK: usize = 4 * 1024 * 1024;

/// Error with a code the frontend translates, plus a technical detail.
#[derive(Debug)]
pub struct JobError {
    pub code: &'static str,
    pub detail: String,
}

impl JobError {
    pub fn new(code: &'static str, detail: impl ToString) -> Self {
        Self { code, detail: detail.to_string() }
    }
    pub fn cancelled() -> Self {
        Self::new("E_CANCELLED", "")
    }
}

impl std::fmt::Display for JobError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}|{}", self.code, self.detail)
    }
}

pub type JobResult<T> = Result<T, JobError>;

#[derive(Serialize, Clone, Debug)]
pub struct Progress {
    /// "prepare" | "write" | "read" | "verify" | "finish"
    pub phase: &'static str,
    pub done: u64,
    pub total: u64,
    /// bytes per second (smoothed)
    pub speed: f64,
    /// seconds left, -1 when unknown
    pub eta: f64,
    /// grid cells with errors in this phase
    pub bad: Vec<u32>,
}

/// Sends throttled progress events for one phase.
pub struct Reporter<'a> {
    phase: &'static str,
    total: u64,
    emit: &'a dyn Fn(Progress),
    last_emit: Instant,
    last_done: u64,
    last_tick: Instant,
    speed: f64,
    bad: Vec<u32>,
}

impl<'a> Reporter<'a> {
    pub fn new(phase: &'static str, total: u64, emit: &'a dyn Fn(Progress)) -> Self {
        let now = Instant::now();
        let r = Self { phase, total, emit, last_emit: now, last_done: 0, last_tick: now, speed: 0.0, bad: Vec::new() };
        r.send(0);
        r
    }

    fn send(&self, done: u64) {
        let eta = if self.speed > 1.0 && self.total > done { (self.total - done) as f64 / self.speed } else { -1.0 };
        (self.emit)(Progress { phase: self.phase, done, total: self.total, speed: self.speed, eta, bad: self.bad.clone() });
    }

    pub fn update(&mut self, done: u64) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f64();
        if dt >= 0.25 {
            let inst = done.saturating_sub(self.last_done) as f64 / dt;
            self.speed = if self.speed == 0.0 { inst } else { self.speed * 0.7 + inst * 0.3 };
            self.last_done = done;
            self.last_tick = now;
        }
        if now.duration_since(self.last_emit) >= Duration::from_millis(100) {
            self.last_emit = now;
            self.send(done);
        }
    }

    pub fn mark_bad(&mut self, from: u64, to: u64) {
        if self.total == 0 {
            return;
        }
        let a = (from * CELLS / self.total).min(CELLS - 1) as u32;
        let b = (to.saturating_sub(1) * CELLS / self.total).min(CELLS - 1) as u32;
        for c in a..=b {
            if !self.bad.contains(&c) {
                self.bad.push(c);
            }
        }
    }

    pub fn bad_cells(&self) -> usize {
        self.bad.len()
    }

    pub fn finish(&self, done: u64) {
        self.send(done);
    }
}

/// Reads until `buf` is full or the end of the stream is reached.
pub fn read_full(r: &mut dyn Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

fn round_up(n: usize, sector: usize) -> usize {
    n.div_ceil(sector) * sector
}

fn check_cancel(cancel: &AtomicBool) -> JobResult<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(JobError::cancelled())
    } else {
        Ok(())
    }
}

/// Flushes written data to the card from time to time, so the progress shows the real speed
/// instead of the speed of the page cache.
fn periodic_sync(dev: &File) -> io::Result<()> {
    dev.sync_data()?;
    #[cfg(target_os = "linux")]
    unsafe {
        use std::os::fd::AsRawFd;
        libc::posix_fadvise(dev.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
    }
    Ok(())
}

/// Drops cached pages of the device so that verifying really reads from the card.
pub fn drop_cache(dev: &File) {
    #[cfg(target_os = "linux")]
    unsafe {
        use std::os::fd::AsRawFd;
        libc::posix_fadvise(dev.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
    }
    let _ = dev;
}

/// Writes the (already decompressed) image stream to the device.
/// `src_pos` returns how far the source file has been read; progress is based on it, so
/// compressed images show a correct bar too. Returns the number of image bytes written.
pub fn write_image(
    src: &mut dyn Read,
    src_pos: &dyn Fn() -> u64,
    src_total: u64,
    dev: &mut File,
    dev_size: u64,
    sector: usize,
    cancel: &AtomicBool,
    emit: &dyn Fn(Progress),
) -> JobResult<u64> {
    let mut rep = Reporter::new("write", src_total, emit);
    dev.seek(SeekFrom::Start(0)).map_err(|e| JobError::new("E_WRITE_DEVICE", e))?;
    let mut buf = vec![0u8; CHUNK];
    let mut written: u64 = 0;
    let mut since_sync: u64 = 0;
    loop {
        check_cancel(cancel)?;
        let n = read_full(src, &mut buf).map_err(|e| JobError::new("E_READ_IMAGE", e))?;
        if n == 0 {
            break;
        }
        if written + n as u64 > dev_size {
            return Err(JobError::new("E_TOO_SMALL", format!("{} > {}", written + n as u64, dev_size)));
        }
        // raw devices only take whole sectors: pad the last piece with zeros
        let len = round_up(n, sector);
        buf[n..len].fill(0);
        dev.write_all(&buf[..len]).map_err(|e| JobError::new("E_WRITE_DEVICE", format!("@{written}: {e}")))?;
        written += n as u64;
        since_sync += len as u64;
        if since_sync >= 64 * 1024 * 1024 {
            periodic_sync(dev).map_err(|e| JobError::new("E_WRITE_DEVICE", e))?;
            since_sync = 0;
        }
        rep.update(src_pos().min(src_total));
    }
    dev.flush().map_err(|e| JobError::new("E_WRITE_DEVICE", e))?;
    dev.sync_all().map_err(|e| JobError::new("E_WRITE_DEVICE", e))?;
    rep.finish(src_total);
    Ok(written)
}

/// Reads `len` bytes from the device into `out`.
pub fn read_device(
    dev: &mut File,
    len: u64,
    out: &mut dyn Write,
    cancel: &AtomicBool,
    emit: &dyn Fn(Progress),
) -> JobResult<()> {
    let mut rep = Reporter::new("read", len, emit);
    dev.seek(SeekFrom::Start(0)).map_err(|e| JobError::new("E_READ_DEVICE", e))?;
    let mut buf = vec![0u8; CHUNK];
    let mut pos: u64 = 0;
    while pos < len {
        check_cancel(cancel)?;
        let want = ((len - pos) as usize).min(CHUNK);
        dev.read_exact(&mut buf[..want]).map_err(|e| JobError::new("E_READ_DEVICE", format!("@{pos}: {e}")))?;
        out.write_all(&buf[..want]).map_err(|e| JobError::new("E_WRITE_FILE", e))?;
        pos += want as u64;
        rep.update(pos);
    }
    out.flush().map_err(|e| JobError::new("E_WRITE_FILE", e))?;
    rep.finish(len);
    Ok(())
}

/// Compares `len` bytes of `src` (the image) with the device, block by block.
/// Differences are marked in the verify grid. Returns the number of bad cells.
pub fn verify(
    src: &mut dyn Read,
    len: u64,
    dev: &mut File,
    sector: usize,
    cancel: &AtomicBool,
    emit: &dyn Fn(Progress),
) -> JobResult<usize> {
    let mut rep = Reporter::new("verify", len, emit);
    dev.seek(SeekFrom::Start(0)).map_err(|e| JobError::new("E_READ_DEVICE", e))?;
    let mut a = vec![0u8; CHUNK];
    let mut b = vec![0u8; CHUNK];
    let mut pos: u64 = 0;
    while pos < len {
        check_cancel(cancel)?;
        let want = ((len - pos) as usize).min(CHUNK);
        let n = read_full(src, &mut a[..want]).map_err(|e| JobError::new("E_READ_IMAGE", e))?;
        if n < want {
            // image shorter than expected: the rest counts as wrong
            rep.mark_bad(pos + n as u64, len);
            break;
        }
        let dlen = round_up(n, sector);
        match dev.read_exact(&mut b[..dlen]) {
            Ok(()) => {
                if a[..n] != b[..n] {
                    let first = a[..n].iter().zip(&b[..n]).position(|(x, y)| x != y).unwrap_or(0);
                    let last = n - a[..n].iter().zip(&b[..n]).rev().position(|(x, y)| x != y).unwrap_or(0);
                    rep.mark_bad(pos + first as u64, pos + last as u64);
                }
            }
            Err(_) => {
                rep.mark_bad(pos, pos + n as u64);
                // skip the unreadable chunk and carry on
                dev.seek(SeekFrom::Start(pos + dlen as u64)).map_err(|e| JobError::new("E_READ_DEVICE", e))?;
            }
        }
        pos += n as u64;
        rep.update(pos);
    }
    rep.finish(len);
    Ok(rep.bad_cells())
}

/// End of the last partition (MBR or GPT) in bytes, rounded up to `sector`.
/// Used for "only used area" images, which are much smaller than the whole card.
pub fn partition_end(dev: &mut File, dev_size: u64, sector: u64) -> Option<u64> {
    const LBA: u64 = 512;
    let mut mbr = vec![0u8; 1024];
    dev.seek(SeekFrom::Start(0)).ok()?;
    dev.read_exact(&mut mbr).ok()?;
    if mbr[510] != 0x55 || mbr[511] != 0xAA {
        return None;
    }
    let mut end: u64 = 0;
    let mut gpt = false;
    for i in 0..4 {
        let e = &mbr[446 + i * 16..446 + (i + 1) * 16];
        let typ = e[4];
        if typ == 0 {
            continue;
        }
        if typ == 0xEE {
            gpt = true;
            continue;
        }
        let start = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as u64;
        let count = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as u64;
        // extended partitions contain the logical ones, so their end covers them
        end = end.max((start + count) * LBA);
    }
    if gpt {
        let h = &mbr[512..1024];
        if &h[0..8] != b"EFI PART" {
            return None;
        }
        let entries_lba = u64::from_le_bytes(h[72..80].try_into().ok()?);
        let num = u32::from_le_bytes(h[80..84].try_into().ok()?) as u64;
        let size = u32::from_le_bytes(h[84..88].try_into().ok()?) as u64;
        if size < 128 || num == 0 || num * size > 1024 * 1024 {
            return None;
        }
        let bytes = ((num * size).div_ceil(LBA) * LBA) as usize;
        let mut tab = vec![0u8; bytes];
        dev.seek(SeekFrom::Start(entries_lba * LBA)).ok()?;
        dev.read_exact(&mut tab).ok()?;
        for i in 0..num as usize {
            let e = &tab[i * size as usize..(i + 1) * size as usize];
            if e[0..16].iter().all(|&x| x == 0) {
                continue;
            }
            let last = u64::from_le_bytes(e[40..48].try_into().ok()?);
            end = end.max((last + 1) * LBA);
        }
        // keep room for the backup GPT (33 sectors), so tools can repair it later
        end += 33 * LBA;
    }
    if end == 0 {
        return None;
    }
    let end = end.div_ceil(sector) * sector;
    Some(end.min(dev_size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("slaxxcopy-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.join(name)
    }

    fn pattern(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i * 31 % 251) as u8).collect()
    }

    fn rw(path: &std::path::Path, size: u64) -> File {
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path).unwrap();
        f.set_len(size).unwrap();
        f
    }

    #[test]
    fn write_then_verify_ok() {
        let img = pattern(9 * 1024 * 1024 + 300); // not sector aligned
        let mut dev = rw(&tmp("dev1"), 16 * 1024 * 1024);
        let cancel = AtomicBool::new(false);
        let pos = AtomicU64::new(0);
        let mut src = &img[..];
        let n = write_image(&mut src, &|| pos.load(Ordering::Relaxed), img.len() as u64, &mut dev, 16 << 20, 512, &cancel, &|_| {}).unwrap();
        assert_eq!(n, img.len() as u64);
        let mut src = &img[..];
        let bad = verify(&mut src, n, &mut dev, 512, &cancel, &|_| {}).unwrap();
        assert_eq!(bad, 0);
    }

    #[test]
    fn verify_finds_bad_block() {
        let img = pattern(10 * 1024 * 1024);
        let p = tmp("dev2");
        let mut dev = rw(&p, 10 * 1024 * 1024);
        let cancel = AtomicBool::new(false);
        let mut src = &img[..];
        write_image(&mut src, &|| 0, img.len() as u64, &mut dev, 10 << 20, 512, &cancel, &|_| {}).unwrap();
        // damage a byte at 50 %
        dev.seek(SeekFrom::Start(5 * 1024 * 1024)).unwrap();
        dev.write_all(&[0xFF ^ img[5 * 1024 * 1024]]).unwrap();
        let last = std::cell::RefCell::new(Vec::new());
        let mut src = &img[..];
        let bad = verify(&mut src, img.len() as u64, &mut dev, 512, &cancel, &|p| *last.borrow_mut() = p.bad).unwrap();
        assert_eq!(bad, 1);
        assert_eq!(last.borrow().as_slice(), &[50]);
    }

    #[test]
    fn too_small() {
        let img = pattern(2 * 1024 * 1024);
        let mut dev = rw(&tmp("dev3"), 1024 * 1024);
        let cancel = AtomicBool::new(false);
        let mut src = &img[..];
        let e = write_image(&mut src, &|| 0, img.len() as u64, &mut dev, 1 << 20, 512, &cancel, &|_| {}).unwrap_err();
        assert_eq!(e.code, "E_TOO_SMALL");
    }

    #[test]
    fn cancel_stops() {
        let img = pattern(8 * 1024 * 1024);
        let mut dev = rw(&tmp("dev4"), 8 * 1024 * 1024);
        let cancel = AtomicBool::new(true);
        let mut src = &img[..];
        let e = write_image(&mut src, &|| 0, img.len() as u64, &mut dev, 8 << 20, 512, &cancel, &|_| {}).unwrap_err();
        assert_eq!(e.code, "E_CANCELLED");
    }

    #[test]
    fn read_device_copies() {
        let img = pattern(5 * 1024 * 1024);
        let p = tmp("dev5");
        std::fs::write(&p, &img).unwrap();
        let mut dev = File::open(&p).unwrap();
        let mut out = Vec::new();
        read_device(&mut dev, img.len() as u64, &mut out, &AtomicBool::new(false), &|_| {}).unwrap();
        assert_eq!(out, img);
    }

    #[test]
    fn mbr_end() {
        let mut disk = vec![0u8; 4 * 1024 * 1024];
        disk[510] = 0x55;
        disk[511] = 0xAA;
        // partition 1: start 2048, 1024 sectors; partition 2: start 4096, 2048 sectors
        let mut put = |i: usize, typ: u8, start: u32, count: u32| {
            let o = 446 + i * 16;
            disk[o + 4] = typ;
            disk[o + 8..o + 12].copy_from_slice(&start.to_le_bytes());
            disk[o + 12..o + 16].copy_from_slice(&count.to_le_bytes());
        };
        put(0, 0x0c, 2048, 1024);
        put(1, 0x83, 4096, 2048);
        let p = tmp("mbr");
        std::fs::write(&p, &disk).unwrap();
        let mut f = File::open(&p).unwrap();
        assert_eq!(partition_end(&mut f, disk.len() as u64, 512), Some(6144 * 512));
    }

    #[test]
    fn gpt_end() {
        let mut disk = vec![0u8; 8 * 1024 * 1024];
        disk[510] = 0x55;
        disk[511] = 0xAA;
        disk[446 + 4] = 0xEE;
        let h = 512;
        disk[h..h + 8].copy_from_slice(b"EFI PART");
        disk[h + 72..h + 80].copy_from_slice(&2u64.to_le_bytes());
        disk[h + 80..h + 84].copy_from_slice(&128u32.to_le_bytes());
        disk[h + 84..h + 88].copy_from_slice(&128u32.to_le_bytes());
        let e = 1024 + 128; // second entry
        disk[e] = 1;
        disk[e + 32..e + 40].copy_from_slice(&2048u64.to_le_bytes());
        disk[e + 40..e + 48].copy_from_slice(&9999u64.to_le_bytes());
        let p = tmp("gpt");
        std::fs::write(&p, &disk).unwrap();
        let mut f = File::open(&p).unwrap();
        assert_eq!(partition_end(&mut f, disk.len() as u64, 512), Some((10000 + 33) * 512));
    }
}
