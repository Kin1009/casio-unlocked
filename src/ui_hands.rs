//! Test builds only: the window worked from outside without a mouse or a picture of the screen (tools/fake-calc.py, on Linux,
//! Windows and macOS alike). CU_HANDS is a folder: the window writes what it shows to "now" there and does what "do" says.
//! A press is a mouse press at the middle of the button, put in where the system's own would come in.

use super::*;
use gpui::{AnyWindowHandle, KeyUpEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, canvas, point};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

thread_local! {
    /// What can be pressed on the frame being drawn: kind, name, where.
    static SHOWN: RefCell<Vec<(&'static str, String, Bounds<Pixels>)>> = const { RefCell::new(vec![]) };
    static FRAMES: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn new_frame() {
    SHOWN.with(|s| s.borrow_mut().clear());
    FRAMES.with(|f| f.set(f.get() + 1));
}

/// Goes into a button and says where it ends up.
pub(super) fn mark(kind: &'static str, id: String) -> impl IntoElement {
    canvas(move |b, _, _| SHOWN.with(|s| s.borrow_mut().push((kind, id, b))), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

pub(super) fn start(window: AnyWindowHandle, cx: &mut App) {
    let Some(dir) = std::env::var_os("CU_HANDS").map(PathBuf::from) else { return };
    log::line("hands: worked by a test");
    cx.spawn(async move |cx| {
        let (mut done, mut taken, mut missed, mut said) = (0u64, 0u64, 0u64, String::new());
        let (mut seen, mut idle, mut helped) = (0, 0, 0);
        loop {
            cx.background_executor().timer(Duration::from_millis(100)).await;
            // "NUMBER VERB WORDS": each number once.
            let todo = std::fs::read_to_string(dir.join("do")).unwrap_or_default();
            let mut w = todo.trim().splitn(3, ' ');
            let (n, verb, what) = (w.next().and_then(|n| n.parse().ok()).unwrap_or(0), w.next().unwrap_or_default(), w.next().unwrap_or_default());
            let r = window.update(cx, |_, win, cx| {
                if n > taken {
                    taken = n;
                    if !act(verb, what, win, cx) {
                        missed = n;
                    }
                } else if taken > done {
                    // Done once what came of it is drawn: until then the buttons below are the last screen's.
                    win.draw(cx).clear();
                    done = taken;
                }
                let s = win.viewport_size();
                let mut now = format!("done {done}\nmissed {missed}\nsize {} {} {}\n", f32::from(s.width), f32::from(s.height), win.scale_factor());
                SHOWN.with(|s| {
                    for (kind, id, b) in s.borrow().iter() {
                        let c = b.center();
                        now += &format!("{kind} {} {} {id}\n", f32::from(c.x) as i32, f32::from(c.y) as i32);
                    }
                });
                // Every 100 ms it is asked to draw. Where nothing makes it (Xvfb without a window manager), it is drawn here, and
                // counted: a system that draws by itself needs no help.
                let frames = FRAMES.with(Cell::get);
                (seen, idle) = (frames, if frames == seen { idle + 1 } else { 0 });
                if idle > 4 {
                    (idle, helped) = (0, helped + 1);
                    win.draw(cx).clear();
                }
                win.refresh();
                now
            });
            let Ok(now) = r else { return };
            if now != said {
                let new = dir.join("now.new");
                if std::fs::write(&new, format!("{now}frames {}\nhelped {helped}\n", FRAMES.with(Cell::get))).and_then(|_| std::fs::rename(&new, dir.join("now"))).is_ok() {
                    said = now;
                }
            }
        }
    })
    .detach();
}

/// False: there is no such button (any more).
fn act(verb: &str, what: &str, w: &mut Window, cx: &mut App) -> bool {
    match verb {
        "press" => {
            let at = SHOWN.with(|s| s.borrow().iter().find(|b| b.1 == what).map(|b| b.2.center()));
            let Some(position) = at else {
                log::line(&format!("hands: no {what} here"));
                return false;
            };
            let (button, modifiers, click_count) = (MouseButton::Left, Modifiers::default(), 1);
            w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers }), cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count, first_mouse: false }), cx);
            w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count }), cx);
            // Off it again, so that nothing stays lit.
            w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: point(px(5.), px(300.)), pressed_button: None, modifiers }), cx);
        }
        "key" => {
            if let Ok(k) = gpui::Keystroke::parse(what) {
                w.dispatch_event(PlatformInput::KeyDown(KeyDownEvent { keystroke: k.clone(), is_held: false }), cx);
                w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: k }), cx);
            }
        }
        "size" => {
            let mut n = what.split(' ').filter_map(|n| n.parse().ok());
            if let (Some(a), Some(b)) = (n.next(), n.next()) {
                w.resize(size(px(a), px(b)));
            }
        }
        #[cfg(windows)]
        "dpi" => dpi(what.parse().unwrap_or(96)),
        _ => log::line(&format!("hands: {verb}?")),
    }
    true
}

/// The message Windows sends when the display's scaling is changed or the window is moved to one with another, with the
/// rectangle it would suggest. From another thread: the window's own is in the middle of something.
#[cfg(windows)]
fn dpi(new: u32) {
    std::thread::spawn(move || {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect, SendMessageW, WM_DPICHANGED};
        let name = crate::spt::wide("Casio Unlocked");
        unsafe {
            let h = FindWindowW(std::ptr::null(), name.as_ptr());
            let mut r: RECT = std::mem::zeroed();
            if h.is_null() || GetWindowRect(h, &mut r) == 0 {
                return log::line("hands: no window for dpi");
            }
            (r.right, r.bottom) = (r.left + (r.right - r.left) * new as i32 / 96, r.top + (r.bottom - r.top) * new as i32 / 96);
            SendMessageW(h, WM_DPICHANGED, (new | new << 16) as usize, &r as *const RECT as isize);
        }
    });
}
