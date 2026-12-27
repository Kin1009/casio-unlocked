//! The calculator's own error log, \\fls0\\CG100P.LOG: CG100+ (1.0.3 on) adds a record there for every crash and caught
//! error (cg100-addins cgos/src/elog.c). Whenever the calculator's drive is mounted (Add apps, Add files, Update,
//! and both USB Flash steps of the jailbreak) it is read here, sent to the team with this app's log (log::send_calc),
//! and emptied on the calculator only once the relay has said it arrived. No internet: it stays there for next time.
//!
//! The drive is shared with the copy jobs, which unmount and eject it: they hold `job()` while they run. A send that
//! is confirmed while a job runs is emptied by the job itself, just before it ejects (`empty_if_sent`).

use crate::{files, log, storage};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, TryLockError};

pub const NAME: &str = "CG100P.LOG";
/// The file's first line (elog.c ELOG_HEAD). Any other file of that name is left alone.
const HEAD: &[u8] = b"CG100P.LOG 1\n";
/// CG100+ keeps it under 32 KB; a file past twice that isn't its log.
const MAX: u64 = 64 << 10;

pub struct State {
    /// The file's bytes as last sent and confirmed in this run. Kept after it was emptied: "Put files back" can
    /// bring the same file back from the copy on the computer, and then it's emptied again, not sent again.
    sent: Mutex<Option<Vec<u8>>>,
    /// Held while one log is being sent: never the same one twice at once.
    sending: Mutex<()>,
    /// Held by whoever changes or unmounts the drive.
    drive: Mutex<()>,
}

impl State {
    pub const fn new() -> Self {
        State { sent: Mutex::new(None), sending: Mutex::new(()), drive: Mutex::new(()) }
    }
}

pub static STATE: State = State::new();

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A copy, save or update job's hold on the drive, for as long as it runs.
pub fn job(st: &State) -> MutexGuard<'_, ()> {
    lock(&st.drive)
}

/// The log on the drive at `root`: None when there's none, it's empty, or it isn't CG100+'s.
pub fn read(root: &Path) -> Option<Vec<u8>> {
    let p = root.join(NAME);
    let len = match std::fs::metadata(&p) {
        Ok(m) if m.is_file() && m.len() > 0 => m.len(),
        _ => return None,
    };
    if len > MAX {
        log::line(&format!("calculator log: {NAME} is {len} bytes, not CG100+'s: left alone"));
        return None;
    }
    let d = match files::read_drive(&p) {
        Ok(d) => d,
        Err(e) => {
            log::line(&format!("calculator log: couldn't be read: {e}"));
            return None;
        }
    };
    if !d.starts_with(HEAD) {
        log::line(&format!("calculator log: {NAME} ({len} bytes) isn't CG100+'s: left alone"));
        return None;
    }
    let (c, e) = count(&text(&d));
    (c + e > 0).then_some(d)
}

/// What is sent: its text without the line ends CG100+ fills the file up with, and nothing but text.
pub fn text(d: &[u8]) -> String {
    let t = String::from_utf8_lossy(d);
    let mut s: String = t.trim_end().chars().map(|c| if c.is_control() && c != '\n' { '?' } else { c }).collect();
    s.push('\n');
    s
}

/// Crash records, other records.
pub fn count(t: &str) -> (usize, usize) {
    let heads = t.lines().filter(|l| l.starts_with("== "));
    let all = heads.clone().count();
    let c = heads.filter(|l| l.ends_with(" crash")).count();
    (c, all - c)
}

/// "calculator log: 1 crash, 3 errors"
pub fn title(t: &str) -> String {
    let (c, e) = count(t);
    let n = |k: usize, one: &str, many: &str| format!("{k} {}", if k == 1 { one } else { many });
    format!("calculator log: {}, {}", n(c, "crash", "crashes"), n(e, "error", "errors"))
}

/// Sends `d` (from `read`) with `send` (title, text -> did it arrive?) and empties the file if it did. Returns
/// whether it's known to have arrived, now or earlier in this run.
pub fn deliver(st: &State, root: &Path, d: Vec<u8>, send: impl FnOnce(&str, &str) -> bool) -> bool {
    let Ok(_one) = st.sending.try_lock() else { return false };
    if lock(&st.sent).as_ref() != Some(&d) {
        let t = text(&d);
        let head = title(&t);
        log::line(&format!("{head} ({} bytes), sending", d.len()));
        if !send(&head, &t) {
            log::line("calculator log: not sent (no internet?): kept on the calculator for next time");
            return false;
        }
        log::line("calculator log: sent");
        *lock(&st.sent) = Some(d);
    }
    match st.drive.try_lock() {
        Ok(_g) => empty_if_sent(st, root),
        Err(TryLockError::Poisoned(_)) => empty_if_sent(st, root),
        // A job has the drive: it empties the file before it ejects.
        Err(TryLockError::WouldBlock) => {}
    }
    true
}

/// Empties the file if it is still, byte for byte, the one that was sent. The caller holds the drive.
pub fn empty_if_sent(st: &State, root: &Path) {
    let sent = lock(&st.sent);
    let Some(want) = sent.as_ref() else { return };
    let p = root.join(NAME);
    if !std::fs::metadata(&p).is_ok_and(|m| m.len() == want.len() as u64) || !files::read_drive(&p).is_ok_and(|d| d == *want) {
        return; // emptied already, gone, or CG100+ added to it since
    }
    match files::write_drive(&p, b"") {
        Ok(()) => {
            storage::sync_dir(root);
            log::line("calculator log: emptied on the calculator");
        }
        Err(e) => log::line(&format!("calculator log: couldn't be emptied: {e}")),
    }
}

/// Test builds (--features fake-drive): `casio-unlocked calclog DIR` does to DIR what a mounted drive gets.
#[cfg(feature = "fake-drive")]
pub fn cli(args: &[String]) -> i32 {
    let Some(dir) = args.first() else { return 2 };
    log::start("calclog");
    let root = Path::new(dir);
    match read(root) {
        None => {
            println!("nothing to send");
            0
        }
        Some(d) if deliver(&STATE, root, d.clone(), log::send_calc) => {
            println!("sent");
            0
        }
        Some(_) => {
            println!("not sent");
            1
        }
    }
}
