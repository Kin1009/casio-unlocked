//! Tables back from the calculator (v110files): every CSV file on the calculator's drive that is new or changed
//! is copied to this computer, into "My files" beside the backups (Documents/Casio Unlocked/My files). CG100+'s
//! Statistics, Matrix, Spreadsheet and Graph&Table save their tables as CSV (Tools > CSV > Save As, My files lit
//! first); the plain OS saves them to the drive's root. Add files (src/myfiles.rs) goes the other way.
//!
//! Nothing is ever deleted or written over on either side without asking, so:
//! - the calculator is only read (4 KiB at a time, past the cache: files::read_drive);
//! - a file is written on this computer only where no file is, or over a copy this app wrote that nobody has
//!   changed since (its bytes are still the ones in the record, `RECORD`): that is the calculator's newer table;
//! - where the person changed that copy, or a file of theirs has the name, the new table goes beside it as
//!   "Name 2.csv" (then 3, ...);
//! - a copy the person deleted from this computer comes back only when the table on the calculator changes.
//!
//! Where they go: the calculator's "My files" folder and its root into the top of the computer's folder, any
//! other folder of the calculator into a folder of that name in it.

use crate::files::read_drive;
use crate::payload::sha256_hex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The computer's folder, inside Casio Unlocked's own (files::place).
pub const DIR: &str = "My files";
/// What this app copied: one line per calculator file, "calculator path<TAB>computer path<TAB>sha-256 of the bytes
/// written". In the computer's folder, so it moves with it.
pub const RECORD: &str = ".copied from the calculator.txt";
/// A CSV bigger than this isn't a table the calculator made (999 rows x 26 columns is about 270 KB).
pub const MAX: u64 = 4 << 20;

/// What one fetch did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fetched {
    /// Computer paths (from the folder) of the files written: new ones, and newer tables over this app's own
    /// unchanged copies.
    pub copied: Vec<String>,
    /// Of those, the ones put beside a file of the same name the person has (or changed): "Name 2.csv".
    pub beside: Vec<String>,
    /// Calculator files that couldn't be read or written: (file, why).
    pub failed: Vec<(String, String)>,
    /// The computer's folder.
    pub folder: PathBuf,
}

/// Folders that aren't the person's (as files::scan skips).
fn skipped(name: &str) -> bool {
    let u = name.to_uppercase();
    ["@MAINMEM", "SYSTEM VOLUME INFORMATION", "$RECYCLE.BIN", ".FSEVENTSD", ".SPOTLIGHT-V100"].contains(&u.as_str()) || u.starts_with(".TRASH")
}

fn is_csv(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(s, e)| !s.is_empty() && e.eq_ignore_ascii_case("csv")) && !name.starts_with('.')
}

/// Every CSV on the drive: (calculator path with '/', where it goes on the computer, size). The root and "My
/// files" go to the top, another folder (one level, as the OS makes them) into its own.
pub fn list(root: &Path) -> Vec<(String, String, u64)> {
    let mut out = vec![];
    let Ok(rd) = fs::read_dir(root) else { return out };
    let mut ents: Vec<_> = rd.flatten().collect();
    ents.sort_by_key(|e| e.file_name());
    for e in ents {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(m) = e.metadata() else { continue };
        if m.is_file() && is_csv(&name) && m.len() <= MAX {
            out.push((name.clone(), name, m.len()));
        } else if m.is_dir() && !skipped(&name) && !name.starts_with('.') {
            let Ok(sub) = fs::read_dir(e.path()) else { continue };
            let mut subs: Vec<_> = sub.flatten().collect();
            subs.sort_by_key(|e| e.file_name());
            for s in subs {
                let n = s.file_name().to_string_lossy().into_owned();
                if s.metadata().is_ok_and(|m| m.is_file() && m.len() <= MAX) && is_csv(&n) {
                    let to = if name.eq_ignore_ascii_case(crate::myfiles::DIR) { n.clone() } else { format!("{name}/{n}") };
                    out.push((format!("{name}/{n}"), to, s.metadata().map_or(0, |m| m.len())));
                }
            }
        }
    }
    out
}

fn read_record(folder: &Path) -> BTreeMap<String, (String, String)> {
    let mut r = BTreeMap::new();
    if let Ok(t) = fs::read_to_string(folder.join(RECORD)) {
        for l in t.lines() {
            let mut p = l.split('\t');
            if let (Some(c), Some(d), Some(h)) = (p.next(), p.next(), p.next()) {
                r.insert(c.to_string(), (d.to_string(), h.to_string()));
            }
        }
    }
    r
}

fn write_record(folder: &Path, r: &BTreeMap<String, (String, String)>) -> std::io::Result<()> {
    let mut t = String::from("# Casio Unlocked: the tables it copied from the calculator (calculator file, copy here, SHA-256 of the copy).\n# A copy whose bytes are still these is written over when the table on the calculator changes; any other file\n# is never written over. Delete this file and every table is copied again, beside the files already here.\n");
    for (c, (d, h)) in r {
        t += &format!("{c}\t{d}\t{h}\n");
    }
    let tmp = folder.join(format!("{RECORD}.new"));
    fs::write(&tmp, t)?;
    fs::rename(&tmp, folder.join(RECORD))
}

/// "Name.csv" with " 2", " 3"... before the extension.
fn numbered(name: &str, k: usize) -> String {
    match name.rsplit_once('.') {
        Some((s, e)) => format!("{s} {k}.{e}"),
        None => format!("{name} {k}"),
    }
}

fn sha_of(p: &Path) -> Option<String> {
    fs::read(p).ok().map(|d| sha256_hex(&d))
}

/// Copies the drive's new and changed CSVs into `folder` (made when there is one to copy).
pub fn fetch(root: &Path, folder: &Path) -> Fetched {
    let mut out = Fetched { folder: folder.to_path_buf(), ..Default::default() };
    let found = list(root);
    if found.is_empty() {
        return out;
    }
    let mut rec = read_record(folder);
    let mut changed = false;
    // Names given in this fetch (two calculator files, one name here: the second goes beside).
    let mut given: Vec<String> = vec![];
    for (calc, to, _) in found {
        let data = match read_drive(&root.join(&calc)) {
            Ok(d) => d,
            Err(e) => {
                out.failed.push((calc, e.to_string()));
                continue;
            }
        };
        let sha = sha256_hex(&data);
        let mut dest = to.clone();
        if let Some((d, h)) = rec.get(&calc) {
            if *h == sha {
                // Copied as it is now: there already (or deleted here on purpose).
                given.push(d.to_lowercase());
                continue;
            }
            // The table changed on the calculator. Its last copy, unchanged here, is written over.
            if sha_of(&folder.join(d)).as_deref() == Some(h.as_str()) {
                dest = d.clone();
            }
        }
        let mine = |p: &str| rec.get(&calc).is_some_and(|(d, h)| d == p && sha_of(&folder.join(p)).as_deref() == Some(h.as_str()));
        let mut k = 1;
        let mut beside = false;
        loop {
            let p = folder.join(&dest);
            let taken = given.contains(&dest.to_lowercase());
            match fs::read(&p) {
                // The same bytes here already (copied by hand, say): nothing to write, it is ours from now.
                Ok(d) if d == data && !taken => break,
                Ok(_) if mine(&dest) && !taken => break,
                Err(_) if !p.exists() && !taken => break,
                _ => {
                    k += 1;
                    beside = true;
                    dest = numbered(&to, k);
                }
            }
        }
        let p = folder.join(&dest);
        let same = fs::read(&p).is_ok_and(|d| d == data);
        if !same {
            let w = p.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| {
                let tmp = p.with_extension("csv.part");
                fs::write(&tmp, &data)?;
                fs::rename(&tmp, &p)
            });
            if let Err(e) = w {
                out.failed.push((calc, e.to_string()));
                continue;
            }
            if fs::read(&p).ok().as_deref() != Some(&data[..]) {
                out.failed.push((calc, "it didn't read back the same on this computer".into()));
                continue;
            }
            out.copied.push(dest.clone());
            if beside {
                out.beside.push(dest.clone());
            }
        }
        given.push(dest.to_lowercase());
        rec.insert(calc, (dest, sha));
        changed = true;
    }
    if changed {
        if let Err(e) = fs::create_dir_all(folder).and_then(|_| write_record(folder, &rec)) {
            out.failed.push((RECORD.into(), e.to_string()));
        }
    }
    out
}

/// The one line the window shows: None when nothing came.
pub fn line(f: &Fetched) -> Option<String> {
    let n = f.copied.len();
    if n == 0 {
        return None;
    }
    let what = if n == 1 { "1 table".to_string() } else { format!("{n} tables") };
    // (from Documents on: the folder people know, without C:\Users\name before it)
    let s = f.folder.display().to_string();
    let shown = s.find("Documents").map_or(s.as_str(), |i| &s[i..]);
    Some(format!("{what} saved on the calculator copied to {shown}."))
}

/// The CLI: `casio-unlocked fromcalc DRIVE FOLDER` does what the window does when the drive is read.
pub fn cli(args: &[String]) -> i32 {
    let (Some(drive), Some(folder)) = (args.first(), args.get(1)) else {
        eprintln!("casio-unlocked fromcalc DRIVE FOLDER");
        return 2;
    };
    let f = fetch(Path::new(drive), Path::new(folder));
    for c in &f.copied {
        println!("copied {c}{}", if f.beside.contains(c) { " (beside a file of that name)" } else { "" });
    }
    for (c, e) in &f.failed {
        println!("failed {c}: {e}");
    }
    println!("{} copied", f.copied.len());
    if f.failed.is_empty() { 0 } else { 1 }
}
