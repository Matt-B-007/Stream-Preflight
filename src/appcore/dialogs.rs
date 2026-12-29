// SPDX-License-Identifier: GPL-3.0-or-later
//! The pop-ups over the window.

use super::*;
use serde_json::{Value, json};

impl App {
    pub(super) fn snap_dialogs(&mut self, _now: f64) -> Value {
        // The test-recording reminder: never over a stream, a test or another dialog.
        let mut recording = Value::Null;
        if self.show_recording_popup
            && self.live.is_none()
            && self.test_handle.is_none()
            && self.report.is_none()
        {
            let now = crate::util::unix_now();
            if self.recording_popup.is_none() {
                match self
                    .st
                    .pending_recordings
                    .iter()
                    .find(|p| p.remind_after <= now)
                    .cloned()
                {
                    Some(r) => {
                        for p in self.st.pending_recordings.iter_mut() {
                            if p.path == r.path {
                                p.remind_after = now + 24 * 3600;
                            }
                        }
                        self.st.save();
                        self.recording_popup = Some(r);
                    }
                    None => self.show_recording_popup = false,
                }
            }
            if let Some(r) = &self.recording_popup {
                recording = self.snap_recording(r);
            }
        }
        if let Some(mut rb) = self.report.take() {
            if rb.dirty {
                rb.dirty = false;
                let sections = self.report_sections(&rb);
                rb.text = report::render(&sections, &rb.id);
            }
            self.report = Some(rb);
        }
        let report = self.report.as_ref().map(|rb| {
            json!({"context": rb.context, "summary": rb.summary, "note": rb.note, "id": rb.id, "text": rb.text,
                "saved": rb.saved.as_ref().map(|p| crate::util::scrub(&p.to_string_lossy())), "error": rb.error,
                "copied": rb.copied, "github_confirm": rb.github_confirm})
        });
        let tour = self.tour.map(|i| {
            let (t, b) = flow::TOUR[i.min(flow::TOUR.len() - 1)];
            json!({"i": i, "n": flow::TOUR.len(), "title": t, "body": b})
        });
        json!({
            "recording": recording,
            "report": report,
            "whats_new": if self.whats_new_open { Some(json!({"version": crate::util::VERSION, "summary": flow::WHATS_NEW_SUMMARY, "items": flow::WHATS_NEW})) } else { None },
            "shortcuts": if self.shortcuts_open { Some(flow::SHORTCUTS.iter().map(|(k, w)| json!([k, w])).collect::<Vec<_>>()) } else { None },
            "tour": tour,
            "commands": flow::matches(&self.command_query).iter()
                .filter_map(|(n, _)| flow::COMMANDS.iter().position(|(m, _)| m == n).map(|i| json!([n, i])))
                .collect::<Vec<_>>(),
        })
    }
}
