//! Test builds only: `casio-unlocked disktest STEP`, the app's own drive code on a virtual disk that stands in for the
//! calculator (CU_FAKE_DRIVE). tools/drive-test.py makes the disk, runs the steps and pulls the disk out half way.

use crate::layout::Layout;
use crate::{cgplus, files, storage};
use std::path::Path;

/// Says that it is ready, and goes on once the script has done its part.
fn wait(what: &str) {
    println!("WAIT {what}");
    let _ = std::io::stdin().read_line(&mut String::new());
}

pub fn cli(args: &[String]) -> i32 {
    let step = args.first().map(String::as_str).unwrap_or_default();
    // Only ever the virtual disk: these steps write to it, below the file system too.
    let Ok(ours) = std::env::var("CU_FAKE_DRIVE") else {
        eprintln!("disktest works on CU_FAKE_DRIVE only");
        return 2;
    };
    let drive = storage::find().filter(|d| d.dev == ours);
    if step == "find" {
        // Every way in which the app looks at a drive, on one line for the script.
        let Some(d) = drive else {
            println!("none");
            return 1;
        };
        return match storage::mount(&d) {
            Ok(root) => {
                let total = storage::total(&root);
                println!("drive={} size={} total={total} free={} layout={} root={}", d.dev, d.size, storage::free(&root), Layout::from_drive(total).tag(), root.display());
                0
            }
            Err(e) => {
                println!("no mount: {e}");
                1
            }
        };
    }
    if step == "eject-gone" {
        // The disk is out already.
        let d = drive.unwrap_or(storage::Drive { dev: ours.clone(), disk: ours, size: 0 });
        let r = storage::eject(&d);
        println!("{r:?}");
        return r.is_err() as i32;
    }
    let Some(d) = drive else {
        println!("no drive");
        return 1;
    };
    let root = match storage::mount(&d) {
        Ok(r) => r,
        Err(e) => {
            println!("no mount: {e}");
            return 1;
        }
    };
    match step {
        // CG100+, a game, and all of it read back. "pull N": stops before change N, for the disk to be pulled.
        "copy" => cgplus::copytest(&root, args.get(1).and_then(|n| n.parse().ok()), &mut || wait("pull")),
        // The person's files to a folder of this computer, off the drive, and back.
        "files" => {
            let to = Path::new(&args[1]);
            let s = match files::save(&root, to, "test", &mut |_, _| {}) {
                Ok(s) => s,
                Err(e) => {
                    println!("save: {e:?}");
                    return 1;
                }
            };
            println!("saved {} files in {}", s.count(), s.folder.display());
            for e in s.list.iter().filter(|e| !e.dir) {
                if let Err(e) = std::fs::remove_file(root.join(&e.name)) {
                    println!("remove: {e}");
                    return 1;
                }
            }
            let r = files::put_back(&s, &root, storage::free(&root), &mut || storage::mount(&d), &mut |_, _| {});
            println!("back: {r:?}");
            r.is_err() as i32
        }
        // "eject", or "eject held": while something has a file of it open.
        "eject" => {
            let held = (args.get(1).map(String::as_str) == Some("held")).then(|| std::fs::File::create(root.join("HELD.TXT")));
            let r = storage::eject(&d);
            println!("eject: {r:?}{}", if held.is_some() { " (a file was open)" } else { "" });
            r.is_err() as i32
        }
        #[cfg(windows)]
        "scsi" => match d.dev.chars().next().and_then(storage::volume_number) {
            Some(n) => crate::spt::disktest(n, &mut wait),
            None => {
                println!(" FAIL no disk number for {}", d.dev);
                1
            }
        },
        _ => {
            eprintln!("disktest find | copy [CHANGE] | files FOLDER | eject [held] | eject-gone | scsi (Windows)");
            2
        }
    }
}
