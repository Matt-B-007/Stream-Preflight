// SPDX-License-Identifier: GPL-3.0-or-later
//! Where versions up to beta.14 put themselves with the one-line installer
//! (~/.local/bin). Preflight now comes from the AUR; this is only used to
//! tell such a copy apart from the running program.

use std::path::PathBuf;

/// Where the one-line installer put the program.
pub fn target() -> Option<PathBuf> {
    crate::util::home_dir().map(|h| h.join(".local/bin/stream-preflight"))
}
