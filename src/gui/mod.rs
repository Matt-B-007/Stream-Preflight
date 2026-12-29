// SPDX-License-Identifier: GPL-3.0-or-later
//! The Linux window: Kirigami (QML on Qt 6) over the Rust logic in appcore.
//! QML reads one JSON snapshot of the app and sends every click back as an
//! action; the Rust side does all the work.

pub mod bridge;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Preflight just added its app menu entry (shown once, as a toast).
pub static MENU_ADDED: AtomicBool = AtomicBool::new(false);
/// The checks are walking through every page.
static CHECKING: AtomicBool = AtomicBool::new(false);
/// Text or numbers on screen that can't be right, found during that walk.
static WRONG: AtomicU32 = AtomicU32::new(0);

#[cxx_qt::bridge]
mod native {
    unsafe extern "C++" {
        include!("stream-preflight/src/gui/app.h");
        fn preflight_run(check: bool) -> i32;
    }
}

/// Text from the C++ side (never null; not kept after the call).
///
/// # Safety
/// `text` must point to `len` readable bytes.
unsafe fn text_of(text: *const std::ffi::c_char, len: usize) -> String {
    if text.is_null() || len == 0 {
        return String::new();
    }
    let b = unsafe { std::slice::from_raw_parts(text.cast::<u8>(), len) };
    String::from_utf8_lossy(b).into_owned()
}

/// Qt's and the pages' own messages, for the log and bug reports.
#[unsafe(no_mangle)]
extern "C" fn preflight_window_message(level: i32, text: *const std::ffi::c_char, len: usize) {
    crate::logger::window_message(level, &unsafe { text_of(text, len) });
}

/// Qt version, style and screens, once at start.
#[unsafe(no_mangle)]
extern "C" fn preflight_window_info(text: *const std::ffi::c_char, len: usize) {
    let t = unsafe { text_of(text, len) };
    log::info!("Window: {}", t.replace('\n', " | "));
    if let Ok(mut g) = crate::logger::WINDOW_INFO.lock() {
        *g = t;
    }
}

/// check: the checks' walk through every page (STREAM_PREFLIGHT_CHECK_WINDOW=1).
pub fn run(menu_added: bool) -> Result<(), String> {
    MENU_ADDED.store(menu_added, Ordering::Relaxed);
    let check = std::env::var_os("STREAM_PREFLIGHT_CHECK_WINDOW").is_some();
    CHECKING.store(check, Ordering::Relaxed);
    let code = native::preflight_run(check);
    let wrong = WRONG.load(Ordering::Relaxed);
    if wrong > 0 {
        for t in crate::logger::troubles() {
            eprintln!("{}", t.text);
        }
        return Err(format!("{wrong} thing(s) on screen look wrong"));
    }
    match code {
        0 => Ok(()),
        code => Err(format!("the window closed with code {code}")),
    }
}
