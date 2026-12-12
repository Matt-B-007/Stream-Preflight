// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings and the uninstall dialog.

use super::*;

/// "Last checked 5 minutes ago" for Settings › Updates.
pub(super) fn last_checked(at: i64, now: i64) -> String {
    if at <= 0 {
        return "Not checked yet".into();
    }
    let ago = (now - at).max(0);
    let when = match ago {
        0..=59 => "just now".to_string(),
        60..=3599 => {
            let m = ago / 60;
            format!("{m} minute{} ago", if m == 1 { "" } else { "s" })
        }
        3600..=86_399 => {
            let h = ago / 3600;
            format!("{h} hour{} ago", if h == 1 { "" } else { "s" })
        }
        _ => {
            let d = ago / 86_400;
            format!("{d} day{} ago", if d == 1 { "" } else { "s" })
        }
    };
    format!("Last checked {when}")
}

pub(super) const TAB_GENERAL: u8 = 0;
pub(super) const TAB_APPEARANCE: u8 = 1;
pub(super) const TAB_UPDATES: u8 = 2;
pub(super) const TAB_PRIVACY: u8 = 3;
pub(super) const TAB_OBS: u8 = 4;
pub(super) const TAB_TRAY: u8 = 5;
// Tabs 6 (Advanced) and 7 (About) are part of About (TAB_UPDATES) now; the
// window maps the old numbers there.

impl App {
    // -----------------------------------------------------------------------
    // Settings, in the same order as the other apps: General · Appearance ·
    // Updates · Privacy · (Preflight's own) · Advanced · About & uninstall.
}

/// Number of files and total bytes in one folder (not counting sub-folders).
/// With `logs_only`, only the .log files count, not the app's marker files.
pub(super) fn folder_size(dir: &std::path::Path, logs_only: bool) -> (usize, u64) {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| !logs_only || e.path().extension().is_some_and(|x| x == "log"))
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .fold((0usize, 0u64), |(n, b), m| (n + 1, b + m.len()))
        })
        .unwrap_or((0, 0))
}
