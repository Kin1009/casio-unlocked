//! Linux: is an add-in built on the CG100+ base open with the cable in? Only read from sysfs, nothing is sent.

use std::fs;
use std::path::Path;

fn rd(dir: &Path, name: &str) -> Option<String> {
    fs::read_to_string(dir.join(name)).ok().map(|s| s.trim().to_string())
}

/// A CASIO (07cf) device with gint's vendor interface (class ff, subclass 77). In OS Update mode the same
/// 07cf:6102 has a storage interface.
pub fn link_present() -> bool {
    let subs = |d: &Path| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    subs(Path::new("/sys/bus/usb/devices")).iter().filter(|d| rd(d, "idVendor").as_deref() == Some("07cf")).any(|d| {
        subs(d).iter().any(|i| rd(i, "bInterfaceClass").as_deref() == Some("ff") && rd(i, "bInterfaceSubClass").as_deref() == Some("77"))
    })
}
