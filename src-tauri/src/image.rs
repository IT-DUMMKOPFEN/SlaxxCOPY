// SlaxxCOPY – image files: detect format, open with on-the-fly decompression, create compressed output.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later

use crate::engine::{JobError, JobResult};
use serde::Serialize;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Img,
    Gz,
    Xz,
    Zip,
}

#[derive(Serialize, Clone, Debug)]
pub struct ImageInfo {
    pub path: String,
    pub name: String,
    pub file_size: u64,
    pub kind: Kind,
    /// size after decompression, when it can be known in advance
    pub size: Option<u64>,
    /// file inside a .zip
    pub inner: Option<String>,
}

pub fn detect(path: &Path) -> io::Result<Kind> {
    let mut f = File::open(path)?;
    let mut m = [0u8; 6];
    let n = crate::engine::read_full(&mut f, &mut m)?;
    let m = &m[..n];
    Ok(if m.starts_with(&[0x1f, 0x8b]) {
        Kind::Gz
    } else if m.starts_with(&[0xFD, b'7', b'z', b'X', b'Z', 0x00]) {
        Kind::Xz
    } else if m.starts_with(b"PK\x03\x04") {
        Kind::Zip
    } else {
        Kind::Img
    })
}

/// Picks the disk image inside a zip: the first .img/.iso/.raw/.bin, otherwise the largest file.
fn zip_entry<R: Read + Seek>(z: &mut zip::ZipArchive<R>) -> Option<usize> {
    let mut best: Option<(usize, u64)> = None;
    for i in 0..z.len() {
        let Ok(e) = z.by_index_raw(i) else { continue };
        if e.is_dir() {
            continue;
        }
        let name = e.name().to_ascii_lowercase();
        if [".img", ".iso", ".raw", ".bin", ".dd"].iter().any(|x| name.ends_with(x)) {
            return Some(i);
        }
        if best.is_none_or(|(_, s)| e.size() > s) {
            best = Some((i, e.size()));
        }
    }
    best.map(|(i, _)| i)
}

pub fn info(path: &str) -> JobResult<ImageInfo> {
    let p = Path::new(path);
    let meta = std::fs::metadata(p).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
    if !meta.is_file() {
        return Err(JobError::new("E_OPEN_IMAGE", "not a file"));
    }
    let kind = detect(p).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
    let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut info = ImageInfo { path: path.to_string(), name, file_size: meta.len(), kind: kind.clone(), size: None, inner: None };
    match kind {
        Kind::Img => info.size = Some(meta.len()),
        Kind::Zip => {
            let f = File::open(p).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
            let mut z = zip::ZipArchive::new(BufReader::new(f)).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
            let i = zip_entry(&mut z).ok_or_else(|| JobError::new("E_OPEN_IMAGE", "zip is empty"))?;
            let e = z.by_index_raw(i).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
            info.size = Some(e.size());
            info.inner = Some(e.name().to_string());
        }
        Kind::Xz => info.size = xz_uncompressed_size(p),
        Kind::Gz => {}
    }
    Ok(info)
}

/// Uncompressed size of an .xz file, read from its index at the end (no decompression needed).
/// Only single-stream files are handled; for others the size stays unknown.
fn xz_uncompressed_size(path: &Path) -> Option<u64> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 32 {
        return None;
    }
    let mut footer = [0u8; 12];
    f.seek(SeekFrom::Start(len - 12)).ok()?;
    f.read_exact(&mut footer).ok()?;
    if &footer[10..12] != b"YZ" {
        return None;
    }
    let backward = (u32::from_le_bytes(footer[4..8].try_into().ok()?) as u64 + 1) * 4;
    if backward > len - 12 || backward > 64 * 1024 * 1024 {
        return None;
    }
    let mut idx = vec![0u8; backward as usize];
    f.seek(SeekFrom::Start(len - 12 - backward)).ok()?;
    f.read_exact(&mut idx).ok()?;
    if idx[0] != 0 {
        return None;
    }
    fn vli(b: &[u8], p: &mut usize) -> Option<u64> {
        let mut v: u64 = 0;
        for i in 0..9 {
            let c = *b.get(*p)?;
            *p += 1;
            v |= ((c & 0x7f) as u64) << (7 * i);
            if c & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }
    let mut p = 1;
    let records = vli(&idx, &mut p)?;
    let mut total = 0u64;
    for _ in 0..records {
        let _unpadded = vli(&idx, &mut p)?;
        total = total.checked_add(vli(&idx, &mut p)?)?;
    }
    Some(total)
}

/// File reader that publishes its position, so progress can follow compressed input.
struct Counting {
    f: File,
    pos: Arc<AtomicU64>,
}

impl Read for Counting {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.f.read(buf)?;
        self.pos.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

impl Seek for Counting {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let p = self.f.seek(to)?;
        self.pos.store(p, Ordering::Relaxed);
        Ok(p)
    }
}

/// Opens the image and hands the decompressed stream to `f`.
pub fn with_reader<T>(path: &str, pos: Arc<AtomicU64>, f: impl FnOnce(&mut dyn Read) -> JobResult<T>) -> JobResult<T> {
    let p = Path::new(path);
    let kind = detect(p).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
    let file = File::open(p).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
    pos.store(0, Ordering::Relaxed);
    let c = Counting { f: file, pos };
    const BUF: usize = 1024 * 1024;
    match kind {
        Kind::Img => f(&mut BufReader::with_capacity(BUF, c)),
        Kind::Gz => f(&mut flate2::read::MultiGzDecoder::new(BufReader::with_capacity(BUF, c))),
        Kind::Xz => f(&mut lzma_rust2::XzReader::new(BufReader::with_capacity(BUF, c), true)),
        Kind::Zip => {
            let mut z = zip::ZipArchive::new(BufReader::with_capacity(BUF, c)).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
            let i = zip_entry(&mut z).ok_or_else(|| JobError::new("E_OPEN_IMAGE", "zip is empty"))?;
            let mut e = z.by_index(i).map_err(|e| JobError::new("E_OPEN_IMAGE", e))?;
            f(&mut e)
        }
    }
}

/// Output file for "card → image", optionally compressed.
pub enum Output {
    Img(BufWriter<File>),
    Gz(flate2::write::GzEncoder<BufWriter<File>>),
    Xz(Box<lzma_rust2::XzWriterMt<BufWriter<File>>>),
}

impl Output {
    pub fn create(path: &str, compress: &str) -> JobResult<Output> {
        let f = File::create(path).map_err(|e| JobError::new("E_WRITE_FILE", e))?;
        let w = BufWriter::with_capacity(4 * 1024 * 1024, f);
        Ok(match compress {
            "gz" => Output::Gz(flate2::write::GzEncoder::new(w, flate2::Compression::new(3))),
            "xz" => {
                let mut o = lzma_rust2::XzOptions::with_preset(3);
                o.set_block_size(std::num::NonZeroU64::new(32 * 1024 * 1024));
                let threads = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(2).clamp(1, 16);
                let x = lzma_rust2::XzWriterMt::new(w, o, threads).map_err(|e| JobError::new("E_WRITE_FILE", e))?;
                Output::Xz(Box::new(x))
            }
            _ => Output::Img(w),
        })
    }

    pub fn finish(self) -> JobResult<()> {
        let w = match self {
            Output::Img(w) => w,
            Output::Gz(g) => g.finish().map_err(|e| JobError::new("E_WRITE_FILE", e))?,
            Output::Xz(x) => x.finish().map_err(|e| JobError::new("E_WRITE_FILE", e))?,
        };
        let f = w.into_inner().map_err(|e| JobError::new("E_WRITE_FILE", e.error().to_string()))?;
        f.sync_all().map_err(|e| JobError::new("E_WRITE_FILE", e))?;
        Ok(())
    }
}

impl Write for Output {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Output::Img(w) => w.write(buf),
            Output::Gz(w) => w.write(buf),
            Output::Xz(w) => w.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Output::Img(w) => w.flush(),
            Output::Gz(w) => w.flush(),
            Output::Xz(w) => w.flush(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Vec<u8> {
        (0..3_000_000u32).map(|i| (i % 97) as u8 ^ (i >> 13) as u8).collect()
    }

    fn roundtrip(compress: &str, kind: Kind) {
        let dir = std::env::temp_dir().join(format!("slaxxcopy-img-{}-{compress}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.img").to_string_lossy().to_string();
        let d = data();
        let mut o = Output::create(&p, compress).unwrap();
        o.write_all(&d).unwrap();
        o.finish().unwrap();
        let i = info(&p).unwrap();
        assert_eq!(i.kind, kind);
        if kind != Kind::Gz {
            assert_eq!(i.size, Some(d.len() as u64));
        }
        let pos = Arc::new(AtomicU64::new(0));
        let back = with_reader(&p, pos.clone(), |r| {
            let mut v = Vec::new();
            r.read_to_end(&mut v).unwrap();
            Ok(v)
        })
        .unwrap();
        assert_eq!(back, d);
        assert_eq!(pos.load(Ordering::Relaxed), i.file_size);
    }

    #[test]
    fn raw() {
        roundtrip("", Kind::Img);
    }
    #[test]
    fn gz() {
        roundtrip("gz", Kind::Gz);
    }
    #[test]
    fn xz() {
        roundtrip("xz", Kind::Xz);
    }

    #[test]
    fn zip_image() {
        let dir = std::env::temp_dir().join(format!("slaxxcopy-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.zip");
        let d = data();
        {
            let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
            let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            z.start_file("readme.txt", o).unwrap();
            z.write_all(b"hello").unwrap();
            z.start_file("os.img", o).unwrap();
            z.write_all(&d).unwrap();
            z.finish().unwrap();
        }
        let ps = p.to_string_lossy().to_string();
        let i = info(&ps).unwrap();
        assert_eq!(i.inner.as_deref(), Some("os.img"));
        assert_eq!(i.size, Some(d.len() as u64));
        let back = with_reader(&ps, Arc::new(AtomicU64::new(0)), |r| {
            let mut v = Vec::new();
            r.read_to_end(&mut v).unwrap();
            Ok(v)
        })
        .unwrap();
        assert_eq!(back, d);
    }
}
