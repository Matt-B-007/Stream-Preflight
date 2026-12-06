// SPDX-License-Identifier: GPL-3.0-or-later
//! The Linux window: Kirigami (QML on Qt 6) over the Rust logic in appcore.
//! QML reads one JSON snapshot of the app and sends every click back as an
//! action; the Rust side does all the work.

pub mod bridge;

use std::sync::atomic::{AtomicBool, Ordering};

/// Preflight just added its app menu entry (shown once, as a toast).
pub static MENU_ADDED: AtomicBool = AtomicBool::new(false);

#[cxx_qt::bridge]
mod native {
    unsafe extern "C++" {
        include!("stream-preflight/src/gui/app.h");
        fn preflight_run(check: bool) -> i32;
    }
}

/// check: the checks' walk through every page (STREAM_PREFLIGHT_CHECK_WINDOW=1).
pub fn run(menu_added: bool) -> Result<(), String> {
    MENU_ADDED.store(menu_added, Ordering::Relaxed);
    let check = std::env::var_os("STREAM_PREFLIGHT_CHECK_WINDOW").is_some();
    match native::preflight_run(check) {
        0 => Ok(()),
        code => Err(format!("the window closed with code {code}")),
    }
}
