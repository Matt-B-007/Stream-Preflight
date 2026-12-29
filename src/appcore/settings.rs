// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings: its tabs and the numbers they show.

use super::*;
use serde_json::{Value, json};

/// "Last checked 5 minutes ago" for Settings › About.
pub(super) fn last_checked(at: i64, now: i64) -> String {
    if at <= 0 {
        return "Not checked yet".into();
    }
    let ago = (now - at).max(0);
    let when = match ago {
        0..=59 => "just now".to_string(),
        60..=3599 => {
            let m = ago / 60;
            format!("{} ago", crate::util::count(m, "minute"))
        }
        3600..=86_399 => {
            let h = ago / 3600;
            format!("{} ago", crate::util::count(h, "hour"))
        }
        _ => {
            let d = ago / 86_400;
            format!("{} ago", crate::util::count(d, "day"))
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

    pub(super) fn snap_settings(&mut self) -> Value {
        let conn_state = self.snap_conn();
        // Storage used by Preflight: folder sizes change rarely, so every 5 seconds.
        let d = crate::util::dirs();
        let storage_rows = [
            ("Bug reports", d.reports.clone(), "Deleted after 14 days"),
            (
                "Logs",
                d.logs.clone(),
                "1 MB per file, the last 3 kept for the app and for the tray",
            ),
            (
                "Viewer preview frames",
                d.previews.clone(),
                "Latest test only",
            ),
            (
                "Saved results per game",
                d.tests.clone(),
                "One small file per game",
            ),
            (
                "Past streams",
                d.streams.clone(),
                "Stream summaries, the last 200 kept",
            ),
        ];
        if self.settings_tab == settings::TAB_PRIVACY
            && self
                .storage_sizes
                .as_ref()
                .is_none_or(|(at, _)| self.clock - at > 5.0)
        {
            let sizes = storage_rows
                .iter()
                .map(|(name, dir, _)| settings::folder_size(dir, *name == "Logs"))
                .collect();
            self.storage_sizes = Some((self.clock, sizes));
        }
        let storage: Vec<Value> = match &self.storage_sizes {
            Some((_, sizes)) => storage_rows.iter().zip(sizes).map(|((name, _, note), (n, b))| json!({
                "name": name, "note": note,
                "size": if *n == 0 { "Empty".to_string() } else { format!("{n} file{} · {}", if *n == 1 { "" } else { "s" }, crate::util::fmt_bytes(*b)) },
            })).collect(),
            None => Vec::new(),
        };
        let monitors: Vec<Value> = self.monitors.iter().map(|m| json!({
            "name": m.name,
            "title": format!("{}{}", m.name, if m.primary { " (main display)" } else { "" }),
            "desc": format!("{} × {} · running at {} Hz · supports up to {} Hz", m.width, m.height, m.current_hz, m.max_hz),
            "slow": if m.underclocked() { Some(format!("Set to {} Hz but can do {} Hz. Change it in your system's display settings.", m.current_hz, m.max_hz)) } else { None },
            "on": self.st.monitor_name == m.name,
        })).collect();
        let st = &self.st;
        let has_tray = self.tray.is_some();
        let platforms: Vec<String> = if st.platforms.is_empty() {
            vec![st.platform.name().to_string()]
        } else {
            st.platforms.clone()
        };
        let now = crate::util::unix_now();
        let recs = &st.pending_recordings;
        let rec_size: u64 = recs.iter().map(|r| r.size).sum();
        let conn = self
            .obs
            .as_ref()
            .filter(|o| o.connected)
            .map(|o| format!("Connected · OBS {}", o.obs_version));
        json!({
            "tab": self.settings_tab,
            "tabs": [["General", settings::TAB_GENERAL], ["Look", settings::TAB_APPEARANCE], ["OBS & PCs", settings::TAB_OBS], ["Notifications & tray", settings::TAB_TRAY], ["Privacy & data", settings::TAB_PRIVACY], ["About", settings::TAB_UPDATES]],
            "values": {
                "default_style": format!("{:?}", st.default_style),
                "theme": format!("{:?}", st.theme),
                "backdrop_grid": st.backdrop_grid, "reduce_motion": st.reduce_motion,
                "advanced_view": st.advanced_view, "text_scale": st.text_scale,
                "minimize_to_tray": st.minimize_to_tray, "close_to_tray": st.close_to_tray && has_tray,
                "live_opens_window": st.live_opens_window || !has_tray,
                "tray_notifications": st.tray_notifications, "notify_test_done": st.notify_test_done,
                "live_alerts": st.live_alerts, "notify_sound": st.notify_sound,
                "remind_delete_recording": st.remind_delete_recording,
                "start_at_login": st.start_at_login, "start_in_tray": st.start_in_tray,
                "network_test_on_scan": st.network_test_on_scan,
                "auto_delete_recordings": st.auto_delete_recordings,
                "obs_remember_password": st.obs_remember_password,
                "obs_host": st.obs_host, "obs_port": st.obs_port,
                "updates_auto": st.updates_auto, "dns_fallback": st.dns_fallback,
                "updates_beta": st.updates_beta, "detailed_log": crate::logger::DETAILED.load(std::sync::atomic::Ordering::Relaxed),
                "multistream_how": st.multistream_how,
                "inflight_auto": st.inflight_auto,
            },
            "platforms": (["Twitch", "YouTube", "Kick"].iter().map(|p| json!({"name": p, "on": platforms.iter().any(|x| x == p)})).collect::<Vec<_>>()),
            "several": platforms.len() > 1,
            "limits_note": crate::network::limits(st.platform).note,
            "has_tray": has_tray,
            "conn": conn,
            "conn_state": conn_state,
            "password_set": !self.password.is_empty(),
            "pcs": self.snap_pcs(),
            "recordings": if recs.is_empty() { "Test recordings: none saved".to_string() } else { format!("Test recordings: {}, {}", crate::util::count(recs.len(), "file"), crate::util::fmt_bytes(rec_size)) },
            "has_recordings": !recs.is_empty(),
            "confirm_clear": self.confirm_clear,
            "update": match &self.update_result {
                Some(Ok(u)) if u.newer => format!("Version {} is out. Update with your AUR helper (for example: paru -Syu).", u.latest),
                Some(Ok(_)) => "You have the newest version.".to_string(),
                Some(Err(e)) => format!("Couldn't check: {e}"),
                None if self.update_rx.is_some() => "Checking…".to_string(),
                None => String::new(),
            },
            "last_checked": settings::last_checked(self.st.last_update_check, now),
            "version": crate::util::VERSION,
            "folders": crate::uninstall::own_folders().iter().map(|(w, p)| format!("{w}: {}", crate::util::scrub(&p.to_string_lossy()))).collect::<Vec<_>>(),
            "style_lines": STYLE_LINES.iter().map(|(s, l)| json!({"id": format!("{s:?}"), "name": style_label(*s), "line": l})).collect::<Vec<_>>(),
            "q": [self.st.q_game_stream(), self.st.q_fps_visuals()],
            "monitors": monitors,
            "monitor_hz": self.st.monitor_hz,
            "monitors_looking": self.monitors.is_empty() && self.scan.is_some(),
            "storage": storage,
            "selftests": self.selftests.iter().map(|t| json!({"name": t.name, "detail": t.detail,
                "tone": match t.status { report::TestStatus::Pass => "good", report::TestStatus::Warn => "warn", report::TestStatus::Fail => "bad" },
                "label": match t.status { report::TestStatus::Pass => "Pass", report::TestStatus::Warn => "Warning", report::TestStatus::Fail => "Fail" }})).collect::<Vec<_>>(),
            "net_test_label": format!("Test my upload speed during scans (up to about {}, at most every 6 hours)", crate::util::fmt_bytes(crate::network::MAX_TEST_BYTES)),
        })
    }

    /// Paired PCs, for Settings › OBS & PCs.
    pub(super) fn snap_pcs(&self) -> Value {
        json!({
            "role": format!("{:?}", self.role()),
            "paired": self.st.paired,
            "code": self.pair_code(),
            "status": self.pair_status,
            "peer": self.peer_line(),
            "kind": self.pairing_kind,
        })
    }

    /// "key=json" from Settings: any plain setting, with side effects for the
    /// few that need them.
    pub(super) fn set_setting(&mut self, arg: &str) {
        let Some((key, raw)) = arg.split_once('=') else {
            return;
        };
        let val: serde_json::Value =
            serde_json::from_str(raw).unwrap_or(serde_json::Value::String(raw.to_string()));
        match key {
            "detailed_log" => {
                crate::logger::set_detailed(val.as_bool().unwrap_or(false));
                return;
            }
            "multistream_how" => {
                self.st.multistream_how = val.as_str().unwrap_or("").to_string();
                self.st.save();
                self.recompute();
                return;
            }
            _ => {}
        }
        // A round trip through JSON sets any field by name.
        let Ok(mut j) = serde_json::to_value(&self.st) else {
            return;
        };
        if j.get(key).is_none() {
            log::warn!("Unknown setting: {key}");
            return;
        }
        j[key] = val;
        match serde_json::from_value::<Settings>(j) {
            Ok(st) => self.st = st,
            Err(e) => {
                log::warn!("Couldn't set {key}: {e}");
                return;
            }
        }
        match key {
            "start_at_login" | "start_in_tray" => {
                if let Err(e) =
                    crate::desktop::set_autostart(self.st.start_at_login, self.st.start_in_tray)
                {
                    self.st.start_at_login = false;
                    self.fail_banner =
                        Some(format!("Couldn't set Preflight to start at login: {e}"));
                }
            }
            "dns_fallback" => crate::doh::ENABLED
                .store(self.st.dns_fallback, std::sync::atomic::Ordering::Relaxed),
            "advanced_view" | "updates_beta" => self.st.updates_beta_set = true,
            "obs_host" | "obs_port" => self.connect_soon(self.clock),
            "obs_remember_password" => {
                if !self.st.obs_remember_password {
                    crate::config::forget_secret();
                } else if !self.password.is_empty() && self.obs_connected() {
                    crate::config::save_secret(&self.password);
                }
            }
            _ => {}
        }
        self.st.save();
        self.recompute();
    }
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
