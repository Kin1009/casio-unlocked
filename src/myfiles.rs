//! My files from 1.0.3: CG100+ reads its own "My files" folder (cg100-addins docs/cudb.md, "The My files folder"),
//! so files are copied there as they are: notes, formula sheets and tables (.txt .md .csv) and the pictures it
//! reads itself (.png .jpg .bmp). Only what it can't read is changed here, on this computer:
//! - a PDF becomes a .cui (one picture a page, as for CUDB: src/cudb.rs);
//! - a picture far bigger than the screen is made smaller (the calculator draws at most 768 x 432 of it anyway);
//! - a picture it can't read (progressive JPEG, interlaced PNG, compressed BMP, GIF, WebP, TIFF) becomes a JPEG
//!   or a PNG;
//! - text that isn't UTF-8 (Notepad's Windows text) becomes UTF-8, the only text the calculator reads.
//! A CG100+ from before 1.0.3 reads only \CUDB\ through INDEX.TXT: \`format_for\` sees which one is on the
//! calculator, and then everything goes the old way (src/cudb.rs) instead.

use crate::cudb::{self, Fail, Item, Kind};
use crate::storage::{self, Copy};
use std::fs;
use std::path::Path;

/// The folder on the drive (cgos/src/cudb.h MYF_DIR).
pub const DIR: &str = "My files";
/// CG100+ reads at most this many entries of the folder (cudb.h CUDB_FIND).
pub const MAX_FILES: usize = 250;
/// The longest name it opens (lib/cg.h FILE_NAME_MAX), extension included. Letters up to U+00FF only.
pub const NAME_MAX: usize = 40;
/// It draws a picture into 768 x 432 at most (twice the screen, so + can zoom in).
pub const BOX: (u32, u32) = (768, 432);
/// Pictures of more pixels than this (4 times that box, e.g. 1536 x 864) are made smaller here: on the
/// calculator they only take space and time (a 12-megapixel photo takes 7-8 s to open).
pub const SHRINK_OVER: u64 = 4 * BOX.0 as u64 * BOX.1 as u64;
/// What the drop area says it takes.
pub const TAKES: &str = "notes (.txt, .md), tables (.csv), pictures (.png, .jpg, .bmp) and PDFs";

/// Where this calculator's CG100+ looks for files.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    /// 1.0.3 on: the "My files" folder, files as they are.
    Folder,
    /// 1.0.0 to 1.0.2: \CUDB\ with INDEX.TXT, everything converted (src/cudb.rs).
    Cudb,
}

/// Does this CG100+ (its .g3a) read the "My files" folder? cgos/src/cudb.c keeps the marker "CU-MYFILES 1" in
/// every build from 1.0.3 on; the first builds with the folder (v101files) are known by their PDF message.
pub fn reads_folder(g3a: &[u8]) -> bool {
    has(g3a, b"CU-MYFILES") || has(g3a, b"PDFs need converting")
}

fn has(h: &[u8], n: &[u8]) -> bool {
    h.windows(n.len()).any(|w| w == n)
}

/// The form for a calculator whose CGOS.g3a is \`cgos\`. None: no CG100+ there, so the one that goes on later
/// (this app's, or any newer) reads the folder.
pub fn format_for(cgos: Option<&[u8]>) -> Format {
    match cgos {
        Some(g) if !reads_folder(g) => Format::Cudb,
        _ => Format::Folder,
    }
}

/// The kind a file name says. None: not a file My files takes.
pub fn kind_of(path: &Path) -> Option<Kind> {
    cudb::kind_of(path)
}

/// Converts one file for \`fmt\`, on its own thread with panics caught (as cudb::convert).
pub fn convert(path: &Path, fmt: Format, progress: impl FnMut(usize, usize) + Send + 'static) -> Result<Item, String> {
    if fmt == Format::Cudb {
        return cudb::convert(path, progress);
    }
    let p = path.to_path_buf();
    let h = std::thread::Builder::new()
        .name("my files convert".into())
        .stack_size(16 << 20)
        .spawn(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| convert_here(&p, progress))))
        .map_err(|e| format!("couldn't start: {e}"))?;
    match h.join() {
        Ok(Ok(r)) => r,
        _ => Err("this file couldn't be read (it may be damaged)".into()),
    }
}

fn convert_here(path: &Path, mut progress: impl FnMut(usize, usize)) -> Result<Item, String> {
    let kind = kind_of(path).ok_or_else(|| format!("not a file My files takes: {TAKES}"))?;
    let meta = fs::metadata(path).map_err(|e| format!("can't open it ({e})"))?;
    cudb::anyhow_free(meta.is_file(), "it's a folder, not a file")?;
    let text = matches!(kind, Kind::Note | Kind::Sheet | Kind::Table);
    let cap = if text { cudb::TEXT_MAX } else { cudb::SOURCE_MAX };
    cudb::anyhow_free(meta.len() <= cap, &format!("it's {} MB; files up to {} MB are taken", cudb::mb10(meta.len()), cap >> 20))?;
    cudb::anyhow_free(meta.len() > 0, "it's empty")?;
    let raw = fs::read(path).map_err(|e| format!("can't read it ({e})"))?;
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext0 = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    let (kind, ext, data, pages, note): (Kind, String, Vec<u8>, usize, Option<String>) = match kind {
        Kind::Note | Kind::Sheet | Kind::Table => {
            let (data, note) = text_as_is(raw)?;
            let s = String::from_utf8_lossy(&data);
            let lower = ext0.to_ascii_lowercase();
            let kind = if kind == Kind::Table {
                cudb::check_csv(&s)?;
                Kind::Table
            } else if lower != "txt" && cudb::has_maths(&s) {
                Kind::Sheet
            } else {
                Kind::Note
            };
            // .markdown is listed by its extension on the calculator: it goes as .md.
            let ext = if lower == "markdown" { "md".to_string() } else { ext0.clone() };
            let shown = if kind == Kind::Table { cudb::CSV_SHOWN } else { cudb::NOTE_SHOWN };
            let cut = (data.len() > shown).then(|| format!("the calculator shows the first {} KB", shown >> 10));
            let note = match (note, cut) {
                (Some(a), Some(b)) => Some(format!("{a}; {b}")),
                (a, b) => a.or(b),
            };
            (kind, ext, data, 0, note)
        }
        Kind::Image => {
            let (data, ext, note) = picture(&raw, &ext0)?;
            (Kind::Image, ext, data, 1, note)
        }
        Kind::Pdf => {
            let (pages, cut) = cudb::pdf_pages(raw, &mut progress)?;
            let n = pages.len();
            let note = Some(if cut { format!("made into pictures, the first {n} pages") } else { "made into pictures for the calculator".to_string() });
            (Kind::Pdf, "cui".to_string(), cudb::cui(&pages)?, n, note)
        }
    };
    let name = calc_name(&stem, &ext);
    let title = name.rsplit_once('.').map_or(name.clone(), |(s, _)| s.to_string());
    Ok(Item { src: path.to_path_buf(), kind, title, ext: "", data, pages, note, name })
}

/// Text as it is when it's UTF-8; Windows-1252 (Notepad, Excel on a UK PC) turned into UTF-8. NUL bytes: not text.
fn text_as_is(raw: Vec<u8>) -> Result<(Vec<u8>, Option<String>), String> {
    if raw.contains(&0) {
        return Err("it isn't text".into());
    }
    if std::str::from_utf8(&raw).is_ok() {
        return Ok((raw, None));
    }
    let s = cudb::to_utf8(&raw).ok_or("it isn't text")?;
    Ok((s.into_bytes(), Some("made UTF-8 (it was saved as Windows text)".into())))
}

/// Can CG100+ (v101files cudb_img.c) read this picture as it is? PNG not interlaced; JPEG baseline or extended,
/// 8-bit, grey or colour (not progressive, CMYK, 12-bit, lossless or arithmetic); BMP not compressed with
/// rows up to 32 KB. Anything else: no.
pub fn calc_reads(raw: &[u8]) -> bool {
    if raw.starts_with(b"\x89PNG\r\n\x1a\n") {
        return raw.get(12..16) == Some(b"IHDR") && raw.get(28) == Some(&0);
    }
    if raw.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        while i + 4 <= raw.len() {
            if raw[i] != 0xFF {
                return false;
            }
            let m = raw[i + 1];
            if m == 0xFF {
                i += 1;
                continue;
            }
            let len = u16::from_be_bytes([raw[i + 2], raw[i + 3]]) as usize;
            match m {
                0xC0 | 0xC1 => {
                    let (p, comps) = (raw.get(i + 4).copied(), raw.get(i + 9).copied());
                    return p == Some(8) && matches!(comps, Some(1) | Some(3));
                }
                0xC2 | 0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => return false,
                0xD9 | 0xDA => return false,
                _ => i += 2 + len,
            }
        }
        return false;
    }
    if raw.starts_with(b"BM") && raw.len() >= 34 {
        let le16 = |o: usize| u16::from_le_bytes([raw[o], raw[o + 1]]) as u64;
        let le32 = |o: usize| u32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
        let w = le32(18) as i32 as i64;
        let bpp = le16(28);
        let comp = le32(30);
        return matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) && matches!(comp, 0 | 3) && w > 0 && (w as u64 * bpp).div_ceil(32) * 4 <= 32 << 10;
    }
    false
}

/// A picture for the folder: (bytes, extension, what was done). As it is when the calculator reads it and it
/// isn't far bigger than the screen; else fitted into 768 x 432 and saved as a JPEG (photos) or PNG.
fn picture(raw: &[u8], ext0: &str) -> Result<(Vec<u8>, String, Option<String>), String> {
    use image::ImageFormat as F;
    let f = cudb::picture_format(raw)?;
    let (w0, h0) = image::ImageReader::with_format(std::io::Cursor::new(raw), f)
        .into_dimensions()
        .map_err(|_| "the picture couldn't be read: it may be damaged".to_string())?;
    let reads = calc_reads(raw);
    let big = w0 as u64 * h0 as u64 > SHRINK_OVER;
    // Decoded even when it goes as it is: a damaged picture is caught here, not on the calculator.
    let img = cudb::decode_picture(raw)?;
    if reads && !big {
        let real = match f {
            F::Png => "png",
            F::Jpeg => "jpg",
            _ => "bmp",
        };
        let same = match f {
            F::Jpeg => matches!(ext0.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "jpe"),
            _ => ext0.eq_ignore_ascii_case(real),
        };
        // A PNG called .jpg goes as .png: the calculator goes by the extension.
        return Ok((raw.to_vec(), if same { ext0.to_string() } else { real.to_string() }, None));
    }
    let (w, h) = img.dimensions();
    let s = (BOX.0 as f64 / w as f64).min(BOX.1 as f64 / h as f64).min(1.0);
    let (nw, nh) = (((w as f64 * s).round() as u32).max(1), ((h as f64 * s).round() as u32).max(1));
    let img = if (nw, nh) == (w, h) { img } else { image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Lanczos3) };
    let photo = matches!(f, F::Jpeg | F::WebP);
    let mut out = vec![];
    if photo {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&img).map_err(|e| e.to_string())?;
    } else {
        image::codecs::png::PngEncoder::new_with_quality(&mut out, image::codecs::png::CompressionType::Best, image::codecs::png::FilterType::Adaptive)
            .write_image(img.as_raw(), nw, nh, image::ExtendedColorType::Rgb8)
            .map_err(|e| e.to_string())?;
    }
    let kind = match f {
        F::Png if !reads => "an interlaced PNG",
        F::Jpeg if !reads => "a JPEG the calculator can't read",
        F::Bmp if !reads => "a compressed BMP",
        F::Gif => "a GIF",
        F::WebP => "a WebP",
        F::Tiff => "a TIFF",
        _ => "",
    };
    let made = if photo { "JPEG" } else { "PNG" };
    let note = if (nw, nh) != (w0, h0) && (nw, nh) != (h0, w0) || big {
        format!("made {nw} x {nh} (it was {w0} x {h0}){}", if kind.is_empty() { String::new() } else { format!(", from {kind}") })
    } else {
        format!("made a {made} (it was {kind})")
    };
    Ok((out, if photo { "jpg".into() } else { "png".into() }, Some(note)))
}

use image::ImageEncoder;

/// A name the calculator opens: letters up to U+00FF, none of \ / : * ? " < > |, no dot or space first,
/// at most 40 characters with the extension. Typographic quotes and dashes become plain ones.
pub fn calc_name(stem: &str, ext: &str) -> String {
    let mut s = String::new();
    for c in stem.chars() {
        match c {
            '\\' | '/' | ':' | '|' => s.push('-'),
            '"' | '\u{201C}' | '\u{201D}' | '\u{2018}' | '\u{2019}' => s.push('\''),
            '*' | '?' | '<' | '>' => {}
            '\u{2013}' | '\u{2014}' => s.push('-'),
            '\u{2026}' => s.push_str("..."),
            c if c.is_control() => s.push(' '),
            c if (c as u32) < 0x7F || (0xA0..=0xFF).contains(&(c as u32)) => s.push(c),
            _ => s.push('_'),
        }
    }
    let ext: String = ext.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let room = NAME_MAX.saturating_sub(ext.len() + 1).max(1);
    let s: String = s.trim_start_matches([' ', '.']).chars().take(room).collect();
    let s = s.trim_end_matches([' ', '.']);
    let s = if s.is_empty() { "File" } else { s };
    if ext.is_empty() { s.to_string() } else { format!("{s}.{ext}") }
}

/// The name with " 2", " 3"... before the extension, still within 40 characters.
fn numbered(name: &str, k: usize) -> String {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let tail = format!(" {k}");
    let room = NAME_MAX - ext.len() - 1 - tail.len();
    let s: String = stem.chars().take(room).collect();
    format!("{}{tail}.{ext}", s.trim_end())
}

/// The drive's folder: the name and size of each entry, folders too (they count towards the 250).
pub fn read_drive(root: &Path) -> Vec<(String, u64)> {
    let mut out = vec![];
    if let Ok(rd) = fs::read_dir(root.join(DIR)) {
        for e in rd.flatten() {
            out.push((e.file_name().to_string_lossy().into_owned(), e.metadata().map_or(0, |m| m.len())));
        }
    }
    out
}

/// The files to write: one per item under "My files/", named as \`item.name\` or numbered when the calculator
/// has a different file of that name. An item whose file is there already, byte for byte, is left out.
/// Refuses (nothing written) past 250 entries in the folder.
pub fn plan(root: &Path, items: &[Item]) -> Result<Vec<Copy>, String> {
    let have = read_drive(root);
    let mut taken: Vec<String> = have.iter().map(|(n, _)| n.to_lowercase()).collect();
    let mut out: Vec<Copy> = vec![];
    for it in items {
        let mut name = it.name.clone();
        let mut k = 1;
        loop {
            let low = name.to_lowercase();
            // On the calculator already (or in this copy already), the same bytes: nothing to do.
            let on_drive = have.iter().any(|(n, s)| n.to_lowercase() == low && *s == it.data.len() as u64)
                && crate::files::read_drive(&root.join(DIR).join(&name)).is_ok_and(|d| d == it.data);
            let in_copy = out.iter().any(|c| c.name.to_lowercase() == format!("{}/{low}", DIR.to_lowercase()) && c.data == it.data);
            if on_drive || in_copy {
                name.clear();
                break;
            }
            if !taken.contains(&low) {
                break;
            }
            k += 1;
            name = numbered(&it.name, k);
        }
        if name.is_empty() {
            continue;
        }
        taken.push(name.to_lowercase());
        out.push(Copy { name: format!("{DIR}/{name}"), data: it.data.clone() });
    }
    if have.len() + out.len() > MAX_FILES {
        return Err(format!("My files holds {MAX_FILES} files at most; the calculator has {} already", have.len()));
    }
    Ok(out)
}

/// Bytes the files take on the drive: whole clusters, and the folder's own cluster when it's new.
pub fn need(root: &Path, files: &[Copy]) -> u64 {
    if files.is_empty() {
        return 0;
    }
    let dir = if root.join(DIR).is_dir() { 0 } else { 4096 };
    dir + storage::bytes_needed(root, files)
}

/// Copies \`items\` into the drive's "My files": plan, space check, then the files, each read back.
/// Returns how many were copied (items already there are skipped).
pub fn install(root: &Path, free: u64, items: &[Item], progress: &mut dyn FnMut(usize, usize)) -> Result<usize, Fail> {
    let files = plan(root, items).map_err(Fail::Refused)?;
    let need = need(root, &files);
    if need > free {
        return Err(Fail::NoSpace { need, free });
    }
    if files.is_empty() {
        return Ok(0);
    }
    fs::create_dir_all(root.join(DIR)).map_err(|e| Fail::Io(e.to_string()))?;
    storage::copy_all(root, &files, progress).map_err(|e| Fail::Io(e.to_string()))?;
    Ok(files.len())
}

/// The CLI: \`casio-unlocked myfiles DIR FILE...\` copies files into DIR (a stand-in for the calculator's drive
/// root) as Add files does: into DIR/My files/, or DIR/CUDB/ when DIR/CGOS.g3a is a CG100+ from before 1.0.3.
pub fn cli(args: &[String]) -> i32 {
    let Some((dir, srcs)) = args.split_first() else {
        eprintln!("casio-unlocked myfiles DIR FILE...");
        return 2;
    };
    let root = Path::new(dir);
    let fmt = format_for(crate::files::read_drive(&root.join("CGOS.g3a")).ok().as_deref());
    println!("format: {}", if fmt == Format::Folder { "folder" } else { "cudb" });
    let mut items = vec![];
    let mut bad = 0;
    for s in srcs {
        match convert(Path::new(s), fmt, |_, _| {}) {
            Ok(it) => {
                let name = if it.name.is_empty() { format!("\"{}\"", it.title) } else { it.name.clone() };
                println!("{}: {} {}, {} B{}", s, it.kind.tag(), name, it.data.len(), it.note.as_ref().map_or(String::new(), |n| format!(" ({n})")));
                items.push(it);
            }
            Err(e) => {
                println!("{s}: not added: {e}");
                bad += 1;
            }
        }
    }
    if let Err(e) = fs::create_dir_all(root) {
        eprintln!("{dir}: {e}");
        return 1;
    }
    let r = match fmt {
        Format::Folder => install(root, u64::MAX, &items, &mut |_, _| {}),
        Format::Cudb => cudb::install(root, u64::MAX, &items, &mut |_, _| {}),
    };
    match r {
        Ok(n) => {
            println!("copied {n} to {}", root.join(if fmt == Format::Folder { DIR } else { cudb::DIR }).display());
            if bad > 0 { 1 } else { 0 }
        }
        Err(e) => {
            eprintln!("{e:?}");
            1
        }
    }
}
