// SPDX-License-Identifier: GPL-3.0-or-later
//! Connect OBS: the three steps in OBS, and the password.

use super::*;
use serde_json::{Value, json};

impl App {
    pub(super) fn snap_get_started(&mut self) -> Value {
        json!({
            "conn": self.snap_conn(),
            "host": self.st.obs_host,
            "port": self.st.obs_port,
            "remember": self.st.obs_remember_password,
        })
    }
}
