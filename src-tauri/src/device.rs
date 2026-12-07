// SlaxxCOPY – find removable drives and open them for raw access on macOS, Linux and Windows.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
//
// Safety rule: only removable media (USB card readers, SD/MMC slots) are ever listed.
// System disks never show up, and the backend re-checks the list before every job.

use crate::engine::{JobError, JobResult};
use serde::Serialize;
use std::fs::File;
use std::process::Command;

#[derive(Serialize, Clone, Debug)]
pub struct Drive {
    /// stable id for this session: /dev/sdb, disk4, 2
    pub id: String,
    /// path shown to the user
    pub path: String,
    pub name: String,
    pub size: u64,
    /// USB, SD, MMC
    pub bus: String,
    pub sector: u32,
    /// mount points of partitions on this drive
    pub mounts: Vec<String>,
    pub read_only: bool,
    /// partition devices to unmount (Linux) / drive letters (Windows)
    #[serde(skip)]
    pub parts: Vec<String>,
}

/// An opened drive. Dropping it releases locks.
pub struct Device {
    pub file: File,
    pub sector: usize,
    #[cfg(windows)]
    _locks: Vec<File>,
}

fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new(cmd);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = c.output().map_err(|e| format!("{cmd}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{cmd}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn list() -> Result<Vec<Drive>, String> {
    imp::list()
}

pub fn find(id: &str) -> JobResult<Drive> {
    let all = list().map_err(|e| JobError::new("E_NODRIVE", e))?;
    all.into_iter().find(|d| d.id == id).ok_or_else(|| JobError::new("E_NODRIVE", id))
}

/// Unmounts all partitions and opens the whole drive (asks for the admin password where needed).
pub fn open(d: &Drive, write: bool) -> JobResult<Device> {
    imp::open(d, write)
}

/// Called after a job: lets the OS re-read the card and ejects it if wanted.
pub fn finish(d: &Drive, dev: Device, eject: bool) {
    imp::finish(d, dev, eject)
}

// ───────────────────────────── Linux ─────────────────────────────
#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use serde_json::Value;

    const SYSTEM_MOUNTS: &[&str] = &["/", "/boot", "/boot/efi", "/efi", "/home", "/usr", "/var", "[SWAP]"];

    fn as_bool(v: &Value) -> bool {
        match v {
            Value::Bool(b) => *b,
            Value::String(s) => s == "1" || s == "true",
            Value::Number(n) => n.as_u64() == Some(1),
            _ => false,
        }
    }
    fn as_u64(v: &Value) -> u64 {
        match v {
            Value::Number(n) => n.as_u64().unwrap_or(0),
            Value::String(s) => s.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }
    fn as_str(v: &Value) -> String {
        v.as_str().unwrap_or("").trim().to_string()
    }

    fn collect_mounts(v: &Value, mounts: &mut Vec<String>, parts: &mut Vec<String>) {
        for c in v["children"].as_array().into_iter().flatten() {
            let mut m: Vec<String> = Vec::new();
            if let Some(s) = c["mountpoint"].as_str() {
                m.push(s.to_string());
            }
            for s in c["mountpoints"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
                if !m.iter().any(|x| x == s) {
                    m.push(s.to_string());
                }
            }
            if !m.is_empty() {
                let p = c["path"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("/dev/{}", as_str(&c["name"])));
                parts.push(p);
                mounts.extend(m);
            }
            collect_mounts(c, mounts, parts);
        }
    }

    pub fn list() -> Result<Vec<Drive>, String> {
        let out = run("lsblk", &["-J", "-b", "-o", "NAME,PATH,SIZE,RM,HOTPLUG,TRAN,MODEL,VENDOR,TYPE,RO,MOUNTPOINT,LOG-SEC"])?;
        let v: Value = serde_json::from_str(&out).map_err(|e| e.to_string())?;
        let mut res = Vec::new();
        for d in v["blockdevices"].as_array().into_iter().flatten() {
            let name = as_str(&d["name"]);
            if as_str(&d["type"]) != "disk" || name.starts_with("loop") || name.starts_with("zram") || name.starts_with("sr") {
                continue;
            }
            let tran = as_str(&d["tran"]).to_lowercase();
            let removable = as_bool(&d["rm"]) || as_bool(&d["hotplug"]) || tran == "usb" || tran == "mmc" || name.starts_with("mmcblk");
            let size = as_u64(&d["size"]);
            if !removable || size == 0 {
                continue;
            }
            let mut mounts = Vec::new();
            let mut parts = Vec::new();
            if let Some(m) = d["mountpoint"].as_str() {
                mounts.push(m.to_string());
                parts.push(format!("/dev/{name}"));
            }
            collect_mounts(d, &mut mounts, &mut parts);
            if mounts.iter().any(|m| SYSTEM_MOUNTS.contains(&m.as_str())) {
                continue; // never offer the disk the system runs from
            }
            let path = d["path"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("/dev/{name}"));
            let model = format!("{} {}", as_str(&d["vendor"]), as_str(&d["model"])).trim().to_string();
            let bus = if tran == "usb" { "USB" } else if tran == "mmc" || name.starts_with("mmcblk") { "SD" } else { "USB" };
            let sector = match as_u64(&d["log-sec"]) { 0 => 512, s => s as u32 };
            res.push(Drive {
                id: path.clone(),
                path,
                name: if model.is_empty() { name.clone() } else { model },
                size,
                bus: bus.into(),
                sector,
                mounts,
                read_only: as_bool(&d["ro"]),
                parts,
            });
        }
        Ok(res)
    }

    fn unmount(d: &Drive) -> JobResult<()> {
        for p in &d.parts {
            if run("udisksctl", &["unmount", "-b", p, "--no-user-interaction"]).is_err() {
                let _ = run("umount", &[p]);
            }
        }
        // check again
        if let Ok(all) = list() {
            if let Some(now) = all.iter().find(|x| x.id == d.id) {
                if !now.mounts.is_empty() {
                    return Err(JobError::new("E_UNMOUNT", now.mounts.join(", ")));
                }
            }
        }
        Ok(())
    }

    /// udisks2 escapes object path names: everything except [A-Za-z0-9] becomes _xx.
    fn escape(name: &str) -> String {
        name.bytes()
            .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("_{b:02x}") })
            .collect()
    }

    fn udisks_open(name: &str, write: bool) -> Result<File, String> {
        use std::collections::HashMap;
        use zbus::zvariant::{OwnedFd, Value};
        let conn = zbus::blocking::Connection::system().map_err(|e| e.to_string())?;
        let path = format!("/org/freedesktop/UDisks2/block_devices/{}", escape(name));
        let proxy = zbus::blocking::Proxy::new(&conn, "org.freedesktop.UDisks2", path.as_str(), "org.freedesktop.UDisks2.Block")
            .map_err(|e| e.to_string())?;
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("flags", Value::from(libc::O_EXCL));
        let mode = if write { "rw" } else { "r" };
        let fd: Option<OwnedFd> = proxy
            .call_with_flags("OpenDevice", zbus::proxy::MethodFlags::AllowInteractiveAuth.into(), &(mode, opts))
            .map_err(|e| e.to_string())?;
        let fd = fd.ok_or("no file descriptor")?;
        let std_fd: std::os::fd::OwnedFd = fd.into();
        Ok(File::from(std_fd))
    }

    pub fn open(d: &Drive, write: bool) -> JobResult<Device> {
        unmount(d)?;
        let file = if unsafe { libc::geteuid() } == 0 {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .write(write)
                .custom_flags(libc::O_EXCL)
                .open(&d.path)
                .map_err(|e| JobError::new("E_OPEN_DEVICE", e))?
        } else {
            let name = d.path.trim_start_matches("/dev/");
            udisks_open(name, write).map_err(|e| JobError::new("E_OPEN_DEVICE", e))?
        };
        Ok(Device { file, sector: d.sector.max(512) as usize })
    }

    pub fn finish(d: &Drive, dev: Device, eject: bool) {
        let _ = dev.file.sync_all();
        drop(dev);
        if eject {
            std::thread::sleep(std::time::Duration::from_millis(800));
            // the desktop may have mounted the new partitions already
            if let Ok(all) = list() {
                if let Some(now) = all.iter().find(|x| x.id == d.id) {
                    for p in &now.parts {
                        let _ = run("udisksctl", &["unmount", "-b", p, "--no-user-interaction"]);
                    }
                }
            }
            if d.bus == "USB" {
                let _ = run("udisksctl", &["power-off", "-b", &d.path, "--no-user-interaction"]);
            }
        }
    }
}

// ───────────────────────────── macOS ─────────────────────────────
#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use plist::Value;

    fn plist_of(args: &[&str]) -> Result<plist::Dictionary, String> {
        let out = Command::new("/usr/sbin/diskutil").args(args).output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).to_string());
        }
        let v = Value::from_reader_xml(&out.stdout[..]).map_err(|e| e.to_string())?;
        v.into_dictionary().ok_or_else(|| "plist".to_string())
    }

    fn b(d: &plist::Dictionary, k: &str) -> bool {
        d.get(k).and_then(|v| v.as_boolean()).unwrap_or(false)
    }
    fn s(d: &plist::Dictionary, k: &str) -> String {
        d.get(k).and_then(|v| v.as_string()).unwrap_or("").to_string()
    }
    fn n(d: &plist::Dictionary, k: &str) -> u64 {
        d.get(k).and_then(|v| v.as_unsigned_integer()).unwrap_or(0)
    }

    fn whole(id: &str) -> String {
        // disk4s2 → disk4
        let rest = id.trim_start_matches("disk");
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        format!("disk{num}")
    }

    /// physical disks the running system lives on
    fn boot_disks() -> Vec<String> {
        let mut v = Vec::new();
        if let Ok(root) = plist_of(&["info", "-plist", "/"]) {
            v.push(whole(&s(&root, "ParentWholeDisk")));
            if let Some(stores) = root.get("APFSPhysicalStores").and_then(|x| x.as_array()) {
                for st in stores {
                    if let Some(d) = st.as_dictionary() {
                        v.push(whole(&s(d, "APFSPhysicalStore")));
                    }
                }
            }
        }
        v
    }

    pub fn list() -> Result<Vec<Drive>, String> {
        let l = plist_of(&["list", "-plist", "physical"])?;
        let boot = boot_disks();
        let mut res = Vec::new();
        let all = l.get("AllDisksAndPartitions").and_then(|x| x.as_array()).cloned().unwrap_or_default();
        for entry in all {
            let Some(e) = entry.as_dictionary() else { continue };
            let id = s(e, "DeviceIdentifier");
            if id.is_empty() || boot.contains(&id) {
                continue;
            }
            let Ok(i) = plist_of(&["info", "-plist", &id]) else { continue };
            let bus = s(&i, "BusProtocol");
            let removable = !b(&i, "Internal") || b(&i, "RemovableMedia") || b(&i, "Removable") || bus == "Secure Digital";
            if !removable || s(&i, "VirtualOrPhysical") == "Virtual" {
                continue;
            }
            let size = match n(&i, "TotalSize") { 0 => n(&i, "Size"), x => x };
            if size == 0 {
                continue;
            }
            let mut mounts = Vec::new();
            let mp = s(e, "MountPoint");
            if !mp.is_empty() {
                mounts.push(mp);
            }
            for p in e.get("Partitions").and_then(|x| x.as_array()).into_iter().flatten() {
                if let Some(pd) = p.as_dictionary() {
                    let mp = s(pd, "MountPoint");
                    if !mp.is_empty() {
                        mounts.push(mp);
                    }
                }
            }
            if mounts.iter().any(|m| m == "/" || m.starts_with("/System")) {
                continue;
            }
            let name = match s(&i, "MediaName") { x if x.is_empty() => s(&i, "IORegistryEntryName"), x => x };
            res.push(Drive {
                path: format!("/dev/{id}"),
                id,
                name,
                size,
                bus: if bus == "Secure Digital" { "SD".into() } else if bus.is_empty() { "USB".into() } else { bus },
                sector: match n(&i, "DeviceBlockSize") { 0 => 512, x => x as u32 },
                mounts,
                read_only: !b(&i, "WritableMedia") && i.contains_key("WritableMedia"),
                parts: Vec::new(),
            });
        }
        Ok(res)
    }

    /// Opens a device through /usr/libexec/authopen, which asks for the admin password
    /// and passes back an open file descriptor over a socket (as Raspberry Pi Imager does).
    fn authopen(path: &str, write: bool) -> Result<File, String> {
        use nix::sys::socket::{recvmsg, ControlMessageOwned, MsgFlags};
        use std::io::IoSliceMut;
        use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
        use std::os::unix::net::UnixStream;
        use std::process::Stdio;

        let (parent, child) = UnixStream::pair().map_err(|e| e.to_string())?;
        let flags = if write { libc::O_RDWR } else { libc::O_RDONLY };
        let mut proc = Command::new("/usr/libexec/authopen")
            .args(["-stdoutpipe", "-o", &flags.to_string(), path])
            .stdout(Stdio::from(OwnedFd::from(child)))
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut data = [0u8; 64];
        let mut iov = [IoSliceMut::new(&mut data)];
        let mut cmsg = nix::cmsg_space!([std::os::fd::RawFd; 1]);
        let msg = recvmsg::<()>(parent.as_raw_fd(), &mut iov, Some(&mut cmsg), MsgFlags::empty());
        let mut fd: Option<File> = None;
        if let Ok(msg) = msg {
            if let Ok(cmsgs) = msg.cmsgs() {
                for c in cmsgs {
                    if let ControlMessageOwned::ScmRights(fds) = c {
                        if let Some(&f) = fds.first() {
                            fd = Some(unsafe { File::from_raw_fd(f) });
                        }
                    }
                }
            }
        }
        let status = proc.wait().map_err(|e| e.to_string())?;
        match fd {
            Some(f) if status.success() => Ok(f),
            _ => {
                let mut err = String::new();
                if let Some(mut e) = proc.stderr.take() {
                    use std::io::Read;
                    let _ = e.read_to_string(&mut err);
                }
                Err(if err.trim().is_empty() { format!("authopen: {status}") } else { err.trim().to_string() })
            }
        }
    }

    pub fn open(d: &Drive, write: bool) -> JobResult<Device> {
        let out = Command::new("/usr/sbin/diskutil").args(["unmountDisk", "force", &d.path]).output();
        if let Ok(o) = out {
            if !o.status.success() && !d.mounts.is_empty() {
                return Err(JobError::new("E_UNMOUNT", String::from_utf8_lossy(&o.stderr).trim()));
            }
        }
        // the raw device (rdisk) is many times faster than the buffered one
        let raw = d.path.replace("/dev/disk", "/dev/rdisk");
        let file = authopen(&raw, write).map_err(|e| JobError::new("E_OPEN_DEVICE", e))?;
        Ok(Device { file, sector: d.sector.max(512) as usize })
    }

    pub fn finish(d: &Drive, dev: Device, eject: bool) {
        let _ = dev.file.sync_all();
        drop(dev);
        if eject {
            let _ = Command::new("/usr/sbin/diskutil").args(["eject", &d.path]).output();
        }
    }
}

// ───────────────────────────── Windows ─────────────────────────────
#[cfg(windows)]
mod imp {
    use super::*;
    use serde_json::Value;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::IO::DeviceIoControl;

    const FSCTL_LOCK_VOLUME: u32 = 0x0009_0018;
    const FSCTL_DISMOUNT_VOLUME: u32 = 0x0009_0020;
    const IOCTL_DISK_UPDATE_PROPERTIES: u32 = 0x0007_0140;

    const PS_LIST: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
$r = @(Get-Disk | ForEach-Object {
  $b = "$($_.BusType)"
  if (($b -in '7','12','13','USB','SD','MMC') -and -not $_.IsBoot -and -not $_.IsSystem) {
    [pscustomobject]@{
      n = $_.Number; name = "$($_.FriendlyName)"; size = [uint64]$_.Size; bus = $b
      sec = [uint32]$_.LogicalSectorSize; ro = [bool]$_.IsReadOnly
      letters = @(Get-Partition -DiskNumber $_.Number | Where-Object { $_.DriveLetter } | ForEach-Object { [string]$_.DriveLetter })
    }
  }
})
ConvertTo-Json -Compress -Depth 4 -InputObject $r
"#;

    fn ioctl(h: &File, code: u32) -> bool {
        let mut ret = 0u32;
        unsafe {
            DeviceIoControl(h.as_raw_handle() as _, code, std::ptr::null(), 0, std::ptr::null_mut(), 0, &mut ret, std::ptr::null_mut()) != 0
        }
    }

    pub fn list() -> Result<Vec<Drive>, String> {
        let out = run("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", PS_LIST])?;
        let out = out.trim();
        if out.is_empty() {
            return Ok(Vec::new());
        }
        let v: Value = serde_json::from_str(out).map_err(|e| format!("{e}: {out}"))?;
        let arr = match v {
            Value::Array(a) => a,
            Value::Null => Vec::new(),
            o => vec![o],
        };
        let mut res = Vec::new();
        for d in arr {
            let n = d["n"].as_u64().unwrap_or(u64::MAX);
            let size = d["size"].as_u64().unwrap_or(0);
            if n == u64::MAX || size == 0 {
                continue;
            }
            let bus = match d["bus"].as_str().unwrap_or("") {
                "7" | "USB" => "USB",
                "12" | "SD" => "SD",
                "13" | "MMC" => "MMC",
                _ => "USB",
            };
            let letters: Vec<String> = d["letters"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|s| s.to_string()).collect();
            res.push(Drive {
                id: n.to_string(),
                path: format!(r"\\.\PhysicalDrive{n}"),
                name: d["name"].as_str().unwrap_or("").to_string(),
                size,
                bus: bus.into(),
                sector: d["sec"].as_u64().filter(|&s| s > 0).unwrap_or(512) as u32,
                mounts: letters.iter().map(|l| format!("{l}:\\")).collect(),
                read_only: d["ro"].as_bool().unwrap_or(false),
                parts: letters,
            });
        }
        Ok(res)
    }

    pub fn open(d: &Drive, write: bool) -> JobResult<Device> {
        // lock and dismount every volume of the card, keep the locks while we work
        let mut locks = Vec::new();
        for l in &d.parts {
            let vp = format!(r"\\.\{l}:");
            let v = std::fs::OpenOptions::new().read(true).write(true).open(&vp).map_err(|e| JobError::new("E_UNMOUNT", format!("{vp}: {e}")))?;
            if !ioctl(&v, FSCTL_LOCK_VOLUME) {
                return Err(JobError::new("E_UNMOUNT", format!("{l}: {}", std::io::Error::last_os_error())));
            }
            ioctl(&v, FSCTL_DISMOUNT_VOLUME);
            locks.push(v);
        }
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(write)
            .open(&d.path)
            .map_err(|e| JobError::new("E_OPEN_DEVICE", e))?;
        Ok(Device { file, sector: d.sector.max(512) as usize, _locks: locks })
    }

    pub fn finish(_d: &Drive, dev: Device, _eject: bool) {
        let _ = dev.file.sync_all();
        // let Windows read the new partition table
        ioctl(&dev.file, IOCTL_DISK_UPDATE_PROPERTIES);
        drop(dev);
    }
}
