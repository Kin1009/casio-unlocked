//! The search box over the My files list (Add files): names, and the words inside notes, formula sheets and tables,
//! both of the files waiting to be copied and of those already on the calculator. The same rules as the calculator's own
//! search (cg100-addins docs/cudb.md, "Looking for words"): capitals and accents don't matter, - and _ count as spaces,
//! an apostrophe as nothing, Greek letters go by their names; several words: all of them, in any order.

use crate::cudb::Kind;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// CG100+ shows at most this much of a text file (cudb.h CUDB_NOTE_MAX), so words after it are none.
const TEXT_MAX: u64 = 64 * 1024;
/// All the calculator's texts together, at most: far more than its storage usually holds of them.
const ALL_MAX: usize = 8 << 20;

/// Small letters without accents.
fn plain(c: char, out: &mut String) {
    let s = match c {
        '\'' | '\u{2018}' | '\u{2019}' => "",
        '-' | '_' | '\u{2010}'..='\u{2015}' => " ",
        '\u{00C0}'..='\u{00C5}' | '\u{00E0}'..='\u{00E5}' | '\u{0100}'..='\u{0105}' => "a",
        '\u{00C6}' | '\u{00E6}' => "ae",
        '\u{00C7}' | '\u{00E7}' | '\u{0106}'..='\u{010D}' => "c",
        '\u{00C8}'..='\u{00CB}' | '\u{00E8}'..='\u{00EB}' | '\u{0112}'..='\u{011B}' => "e",
        '\u{00CC}'..='\u{00CF}' | '\u{00EC}'..='\u{00EF}' | '\u{0128}'..='\u{0131}' => "i",
        '\u{00D1}' | '\u{00F1}' | '\u{0143}'..='\u{0148}' => "n",
        '\u{00D2}'..='\u{00D6}' | '\u{00D8}' | '\u{00F2}'..='\u{00F6}' | '\u{00F8}' | '\u{014C}'..='\u{0151}' => "o",
        '\u{0152}' | '\u{0153}' => "oe",
        '\u{015A}'..='\u{0161}' => "s",
        '\u{00DF}' => "ss",
        '\u{00D9}'..='\u{00DC}' | '\u{00F9}'..='\u{00FC}' | '\u{0168}'..='\u{0173}' => "u",
        '\u{00DD}' | '\u{00FD}' | '\u{00FF}' => "y",
        '\u{0179}'..='\u{017E}' => "z",
        '\u{03B1}' => "alpha",
        '\u{03B2}' => "beta",
        '\u{03B8}' => "theta",
        '\u{03BB}' => "lambda",
        '\u{03BC}' | '\u{00B5}' => "mu",
        '\u{03C0}' => "pi",
        '\u{03C3}' => "sigma",
        '\u{03C9}' => "omega",
        '\u{00B2}' => "2",
        '\u{00B3}' => "3",
        c if c.is_whitespace() => " ",
        c => {
            out.extend(c.to_lowercase());
            return;
        }
    };
    out.push_str(s);
}

fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        // (a letter with its accent as a sign of its own, as macOS writes names)
        if !('\u{0300}'..='\u{036F}').contains(&c) {
            plain(c, &mut out);
        }
    }
    out
}

/// What was typed, as words. Empty: nothing is looked for, every file is shown.
pub struct Query(Vec<String>);

/// Where a file has the words.
#[derive(Debug, PartialEq)]
pub enum Hit {
    Name,
    /// The line of its text that has one of them, short enough for a row.
    Line(String),
}

impl Query {
    pub fn new(typed: &str) -> Query {
        Query(fold(typed).split_whitespace().map(String::from).collect())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Does a file of this name and text have all the words (some may be in the one, some in the other)?
    pub fn hit(&self, name: &str, text: Option<&str>) -> Option<Hit> {
        let n = fold(name);
        let left: Vec<&String> = self.0.iter().filter(|w| !n.contains(w.as_str())).collect();
        if left.is_empty() {
            return Some(Hit::Name);
        }
        let text = text?;
        let mut missing = left.clone();
        let mut best: (usize, &str) = (0, "");
        for l in text.lines() {
            let f = fold(l);
            let here = left.iter().filter(|w| f.contains(w.as_str())).count();
            if here > best.0 {
                best = (here, l);
            }
            missing.retain(|w| !f.contains(w.as_str()));
            if missing.is_empty() && best.0 == left.len() {
                break;
            }
        }
        missing.is_empty().then(|| Hit::Line(short(best.1, &left)))
    }
}

/// The part of a line around the first of the words, cut at spaces.
fn short(line: &str, words: &[&String]) -> String {
    const LONG: usize = 76;
    let line: String = line.trim().trim_start_matches(['#', '-', '>', ' ']).replace("**", "").split_whitespace().collect::<Vec<_>>().join(" ");
    let all: Vec<char> = line.chars().collect();
    if all.len() <= LONG {
        return line;
    }
    // (the word's place in the folded text, counted back to a character of the line)
    let at = (0..all.len()).find(|&i| {
        let rest = fold(&all[i..all.len().min(i + 60)].iter().collect::<String>());
        words.iter().any(|w| rest.starts_with(w.as_str()))
    });
    let mut from = at.unwrap_or(0).saturating_sub(24);
    while from > 0 && all[from - 1] != ' ' && from < at.unwrap_or(0) {
        from += 1;
    }
    let mut to = all.len().min(from + LONG);
    if to < all.len() {
        while to > from + LONG / 2 && all[to] != ' ' {
            to -= 1;
        }
    }
    let mid: String = all[from..to].iter().collect();
    format!("{}{}{}", if from > 0 { "\u{2026}" } else { "" }, mid.trim(), if to < all.len() { "\u{2026}" } else { "" })
}

/// A file whose words can be looked for: one the calculator opens as text.
pub fn is_text(k: Kind) -> bool {
    matches!(k, Kind::Note | Kind::Sheet | Kind::Table)
}

/// The start of a text file, as much as the calculator shows of it.
pub fn text_of(data: &[u8]) -> String {
    let d = &data[..data.len().min(TEXT_MAX as usize)];
    String::from_utf8_lossy(d).into_owned()
}

/// The texts in the calculator's My files, one after another: (name, text). `stop`: someone wants the drive. A file that
/// can't be read (unplugged, taken away) is left out: it is found by its name.
pub fn read_calc(root: &Path, names: &[(String, u64)], stop: &AtomicBool) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut all = 0;
    for (n, _) in names {
        if stop.load(Ordering::Relaxed) || all > ALL_MAX {
            break;
        }
        if !crate::myfiles::kind_of(Path::new(n)).is_some_and(is_text) {
            continue;
        }
        let mut b = vec![];
        let Ok(f) = fs::File::open(root.join(crate::myfiles::DIR).join(n)) else { continue };
        if f.take(TEXT_MAX).read_to_end(&mut b).is_ok() {
            all += b.len();
            out.push((n.clone(), text_of(&b)));
        }
    }
    out
}
