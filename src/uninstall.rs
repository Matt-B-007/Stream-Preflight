// SPDX-License-Identifier: GPL-3.0-or-later
//! Uninstall: deletes only Preflight's own folders,
//! the program file if asked, and test recordings the user ticks. Never
//! touches OBS, games or anything else.

use std::path::PathBuf;

/// What will be removed, in plain words, for the confirmation list.
pub fn own_folders() -> Vec<(String, PathBuf)> {
    let d = crate::util::dirs();
    let mut v = vec![(
        "Settings and the saved OBS password".to_string(),
        d.config.clone(),
    )];
    if d.data != d.config {
        v.push((
            "History, stream summaries, preview frames and bug reports".to_string(),
            d.data.clone(),
        ));
    }
    if !d.logs.starts_with(&d.data) {
        v.push(("Logs".to_string(), d.logs.clone()));
    }
    v
}

/// Links left where older versions kept their folders (Linux).
fn legacy_links() -> Vec<PathBuf> {
    crate::util::legacy_folders()
        .into_iter()
        .map(|(old, _)| old)
        .filter(|p| {
            std::fs::symlink_metadata(p)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
        })
        .collect()
}

/// Only Preflight's own folders can be removed ("streampreflight" or "stream-preflight").
fn is_own_folder(p: &std::path::Path) -> bool {
    p.to_string_lossy()
        .to_lowercase()
        .replace('-', "")
        .contains("streampreflight")
}

/// The app menu entry and icons (Linux).
pub fn menu_files() -> Vec<PathBuf> {
    crate::desktop::files()
        .into_iter()
        .filter(|p| p.exists())
        .collect()
}

pub fn program_file() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Like `run`, but settings, history and logs are kept unless `delete_settings`.
/// The version kept for "Go back" is always removed with the program.
pub fn run_with(
    recordings: &[PathBuf],
    remove_program: bool,
    delete_settings: bool,
) -> Result<(), String> {
    let mut errors = Vec::new();
    for r in recordings {
        if let Err(e) = std::fs::remove_file(r) {
            errors.push(format!("{}: {e}", r.display()));
        }
    }
    // Only ever Preflight's own folders and program file.
    let mut folders: Vec<PathBuf> = own_folders()
        .into_iter()
        .filter(|_| delete_settings)
        .map(|(_, p)| p)
        .filter(|p| is_own_folder(p))
        .collect();
    if remove_program && !delete_settings {
        folders.push(crate::update::previous_dir());
    }
    let exe = if remove_program {
        program_file().filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().to_lowercase().contains("preflight"))
                .unwrap_or(false)
        })
    } else {
        None
    };
    log::info!("Removing Preflight's own files (program too: {remove_program})");
    // "Start at login" (the Linux entry is also in desktop::files()).
    let _ = crate::desktop::set_autostart(false, false);
    {
        for f in menu_files() {
            let _ = std::fs::remove_file(f);
        }
        for f in &folders {
            if f.exists()
                && let Err(e) = std::fs::remove_dir_all(f)
            {
                errors.push(format!("{}: {e}", f.display()));
            }
        }
        if delete_settings {
            for l in legacy_links().into_iter().filter(|p| is_own_folder(p)) {
                let _ = std::fs::remove_file(l);
            }
        }
        if let Some(e) = &exe
            && let Err(err) = std::fs::remove_file(e)
        {
            errors.push(format!("{}: {err}", e.display()));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}
