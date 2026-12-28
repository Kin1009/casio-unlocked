//! macOS and whatever else has no way to a calculator yet: the app builds and its tests run, so that a port knows where it
//! stands. It would need two things: this file as an IOKit SCSI transport (as src/sg.rs is for Linux), and the drive part
//! below with diskutil (as storage.rs's Linux half with udisksctl).

use crate::proto::{Fail, R, Transport};
use crate::storage::Drive;
use std::path::{Path, PathBuf};
use std::time::Duration;

const NO: &str = "Casio Unlocked can't reach a calculator on this system yet";

pub enum NoCalc {}

impl NoCalc {
    pub fn open() -> R<NoCalc> {
        Err(Fail::Refused(NO.into()))
    }
}

impl Transport for NoCalc {
    fn write(&mut self, _: &[u8]) -> R<()> {
        match *self {}
    }
    fn read(&mut self, _: usize, _: Duration) -> R<Vec<u8>> {
        match *self {}
    }
    fn reconnect(&mut self) -> R<()> {
        match *self {}
    }
}

/// Test builds: CU_FAKE_DRIVE, the folder a made-up drive is mounted at.
pub fn find() -> Option<Drive> {
    #[cfg(feature = "fake-drive")]
    if let Ok(dev) = std::env::var("CU_FAKE_DRIVE") {
        return Path::new(&dev).is_dir().then(|| Drive { disk: dev.clone(), size: total(Path::new(&dev)), dev });
    }
    None
}

pub fn mount(d: &Drive) -> anyhow::Result<PathBuf> {
    let p = PathBuf::from(&d.dev);
    anyhow::ensure!(p.is_dir(), "{NO}");
    Ok(p)
}

pub fn reread(d: &Drive) -> anyhow::Result<PathBuf> {
    mount(d)
}

fn stat(root: &Path) -> Option<libc::statvfs> {
    let c = std::ffi::CString::new(root.as_os_str().as_encoded_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then_some(s)
}

pub fn free(root: &Path) -> u64 {
    stat(root).map_or(0, |s| s.f_bavail as u64 * s.f_frsize as u64)
}

pub fn total(root: &Path) -> u64 {
    stat(root).map_or(0, |s| s.f_blocks as u64 * s.f_frsize as u64)
}

pub fn sync_dir(_root: &Path) {
    unsafe { libc::sync() };
}

pub fn eject(_: &Drive) -> anyhow::Result<()> {
    anyhow::bail!("{NO}")
}
