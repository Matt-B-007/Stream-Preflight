// SPDX-License-Identifier: GPL-3.0-or-later
//! Test: the checklist, live readings, test recordings and the viewer preview.

use super::*;

/// One tile of the readings strip: name, value, sparkline, colour.
pub(super) type Reading = (&'static str, String, Vec<f32>, Tone);

impl App {
    /// The live readings strip: during a test or a stream it follows what's
    /// happening; otherwise it shows the last test. None when there's nothing yet.
    /// The readings strip: only readings that have a value (an unreadable GPU
    /// or a stream that isn't live is left out, not shown as "–"); none at all
    /// before the first test.
    pub(super) fn readings(&self) -> Option<Vec<Reading>> {
        let v: Vec<Reading> = self
            .all_readings()?
            .into_iter()
            .filter(|(_, value, _, _)| value != "–" && value != "not live")
            .collect();
        (!v.is_empty()).then_some(v)
    }

    fn all_readings(&self) -> Option<Vec<Reading>> {
        let fmt = |v: Option<f32>, unit: &str| {
            v.map(|x| format!("{x:.0}{unit}"))
                .unwrap_or_else(|| "–".into())
        };
        let measuring = self
            .test_handle
            .as_ref()
            .map(|h| h.phase() == Phase::Measuring)
            .unwrap_or(false);
        if (measuring || self.live.is_some()) && !self.reading_hist.is_empty() {
            let h = &self.reading_hist;
            let col = |f: fn(&ReadingPoint) -> Option<f32>| {
                let v: Vec<f32> = h.iter().filter_map(f).collect();
                v[v.len().saturating_sub(60)..].to_vec()
            };
            let last = h.back().cloned().unwrap_or_default();
            let gpu = col(|p| p.gpu);
            return Some(vec![
                (
                    "GPU",
                    fmt(last.gpu, "%"),
                    gpu.clone(),
                    if last.gpu.unwrap_or(0.0) >= 92.0 {
                        Tone::Warn
                    } else {
                        Tone::Accent
                    },
                ),
                ("Encoder", fmt(last.enc, "%"), col(|p| p.enc), Tone::Accent),
                (
                    "Stream",
                    last.kbps
                        .map(|k| format!("{k:.0} kbps"))
                        .unwrap_or_else(|| "not live".into()),
                    col(|p| p.kbps),
                    Tone::Accent,
                ),
                (
                    "Skipped",
                    last.skipped
                        .map(|s| format!("{s:.2}%"))
                        .unwrap_or_else(|| "–".into()),
                    col(|p| p.skipped),
                    super::live::loss_colour(last.skipped.unwrap_or(0.0)),
                ),
            ]);
        }
        let t = self.test.as_ref()?;
        let gpu: Vec<f32> = t.samples.iter().filter_map(|s| s.gpu).collect();
        let enc: Vec<f32> = t.samples.iter().filter_map(|s| s.enc).collect();
        let skipped = if t.output_total > 0 {
            Some(t.output_skipped as f32 * 100.0 / t.output_total as f32)
        } else {
            None
        };
        let kbps = self.obs.as_ref().and_then(|o| o.bitrate_kbps);
        Some(vec![
            (
                "GPU · last test",
                fmt(t.gpu_avg, "%"),
                gpu,
                if t.gpu_avg.unwrap_or(0.0) >= 92.0 {
                    Tone::Warn
                } else {
                    Tone::Accent
                },
            ),
            ("Encoder", fmt(t.enc_avg, "%"), enc, Tone::Accent),
            (
                "Stream",
                kbps.map(|k| format!("{k} kbps"))
                    .unwrap_or_else(|| "–".into()),
                Vec::new(),
                Tone::Accent,
            ),
            (
                "Skipped",
                skipped
                    .map(|s| format!("{s:.2}%"))
                    .unwrap_or_else(|| "–".into()),
                Vec::new(),
                super::live::loss_colour(skipped.unwrap_or(0.0)),
            ),
        ])
    }

    /// Adds one point a second to the readings history while testing or live.
    pub(super) fn track_readings(&mut self, now: f64) {
        if now - self.reading_at < 1.0 {
            return;
        }
        self.reading_at = now;
        let (last, test_skipped) = self
            .test_handle
            .as_ref()
            .filter(|h| h.phase() == Phase::Measuring)
            .and_then(|h| h.state.lock().ok().map(|s| (s.last.clone(), s.skipped_pct)))
            .unwrap_or((None, None));
        if last.is_none() && self.live.is_none() {
            if !self.reading_hist.is_empty() && self.test_handle.is_none() {
                self.reading_hist.clear();
            }
            return;
        }
        let point = ReadingPoint {
            gpu: last
                .as_ref()
                .and_then(|s| s.gpu)
                .or_else(|| self.reading_hist.back().and_then(|p| p.gpu)),
            enc: last.as_ref().and_then(|s| s.enc).or_else(|| {
                self.encoders
                    .iter()
                    .filter_map(|e| e.busy)
                    .fold(None, |a: Option<f32>, b| Some(a.map_or(b, |a| a.max(b))))
            }),
            kbps: self.live.as_ref().and_then(|l| l.kbps),
            skipped: self.live.as_ref().map(|l| l.dropped_pct).or(test_skipped),
        };
        self.reading_hist.push_back(point);
        while self.reading_hist.len() > 600 {
            self.reading_hist.pop_front();
        }
    }

    /// Deletes one of Preflight's own test recordings (only on the user's click
    /// or their automatic clean-up choice).
    pub(super) fn delete_recording(&mut self, ctx: &Ctx, path: &str) {
        if !self.st.pending_recordings.iter().any(|p| p.path == path) {
            return;
        }
        let rec = self
            .st
            .pending_recordings
            .iter()
            .find(|p| p.path == path)
            .cloned();
        self.st.pending_recordings.retain(|p| p.path != path);
        self.st.save();
        // Moved aside first, so Undo can bring it back; removed when the notice goes.
        let p = std::path::Path::new(path);
        let aside = undo::aside_name(p);
        let r = match &aside {
            Some(a) => std::fs::rename(p, a),
            None => std::fs::remove_file(p),
        };
        match (r, aside, rec) {
            (Ok(_), Some(moved), Some(rec)) => {
                log::info!("Test recording deleted");
                self.toast_undo(
                    ctx,
                    "Test recording deleted",
                    undo::Undo::Recording { moved, rec },
                );
            }
            (Ok(_), _, _) => self.toast(ctx, "Test recording deleted"),
            (Err(e), _, _) if e.kind() == std::io::ErrorKind::NotFound => {}
            (Err(e), _, _) => self.toast(ctx, format!("Couldn't delete it: {e}")),
        }
    }

    /// The automatic clean-up, when the user turned it on: once the preview is made.
    pub(super) fn auto_clean_recording(&mut self, ctx: &Ctx) {
        if !self.st.auto_delete_recordings {
            return;
        }
        if let Some(p) = self.test.as_ref().and_then(|t| t.recording_path.clone()) {
            self.delete_recording(ctx, &p);
        }
    }

    pub(super) fn scan_items(&self) -> Vec<(Status, String, &'static str, String)> {
        let mut v = Vec::new();
        match &self.hw {
            Some(h) => {
                let strong = h.ram_gb >= 15.0 && h.cpu_threads >= 8 && h.has_hw_encoder();
                let text = match (h.main_gpu(), h.encoders.first()) {
                    (Some(g), Some(e)) => {
                        format!("{} and {}, with {e} for streaming.", g.name, h.cpu)
                    }
                    (Some(g), None) => format!(
                        "{} and {}. No hardware encoder was found, so OBS would stream on the CPU.",
                        g.name, h.cpu
                    ),
                    (None, _) => format!(
                        "{}. No graphics card was found, so OBS would stream on the CPU.",
                        h.cpu
                    ),
                };
                v.push((
                    if strong { Status::Ok } else { Status::Warn },
                    if strong { "Strong" } else { "Limited" }.to_string(),
                    "Hardware",
                    text,
                ));
            }
            None => v.push((
                Status::Unknown,
                "Checking".into(),
                "Hardware",
                "Checking your hardware…".into(),
            )),
        }
        match (&self.obs, &self.obs_error) {
            (Some(o), _) if o.connected => v.push((
                Status::Ok,
                "Connected".into(),
                "OBS",
                format!(
                    "Streaming {} at {} fps, {}, using {}.",
                    o.output_res
                        .map(|r| format!("{}p", r.1))
                        .unwrap_or_else(|| "?".into()),
                    o.fps
                        .map(|f| (f.round() as u32).to_string())
                        .unwrap_or_else(|| "?".into()),
                    o.bitrate_kbps
                        .map(|b| format!("{b} kbps"))
                        .unwrap_or_else(|| "bitrate unknown".into()),
                    o.encoder_kind
                ),
            )),
            (_, Some(e)) => v.push((Status::Warn, "Not connected".into(), "OBS", e.clone())),
            _ => v.push((
                Status::Unknown,
                "Checking".into(),
                "OBS",
                "Looking for OBS…".into(),
            )),
        }
        let found: Vec<&GameResult> = self.games.iter().filter(|g| g.relevant()).collect();
        let read = found
            .iter()
            .filter(|g| g.files.iter().any(|f| f.read_ok))
            .count();
        let waiting = found.len() - read;
        v.push((
            if found.is_empty() {
                Status::Unknown
            } else if waiting > 0 {
                Status::Warn
            } else {
                Status::Ok
            },
            if found.is_empty() {
                "None found".to_string()
            } else if waiting > 0 {
                "Check".into()
            } else {
                "Ready".into()
            },
            "Games",
            if found.is_empty() {
                format!(
                    "None of the {} games Preflight has a profile for were found.",
                    crate::games::profiles().len()
                )
            } else if waiting > 0 {
                format!(
                    "{} found. Settings read for {read}; {waiting} not launched on this PC yet.",
                    found.len()
                )
            } else {
                format!("{} found, and settings read for all of them.", found.len())
            },
        ));
        match &self.net {
            Some(n) if n.ok => {
                let b = self
                    .obs
                    .as_ref()
                    .and_then(|o| o.bitrate_kbps)
                    .unwrap_or(6000);
                let ratio = n.low_mbps / ((b as f32 + 160.0) / 1000.0);
                let s = if ratio >= 3.0 {
                    Status::Ok
                } else if ratio >= 1.0 {
                    Status::Warn
                } else {
                    Status::Bad
                };
                v.push((s, if ratio >= 3.0 { "Plenty" } else if ratio >= 1.0 { "Tight" } else { "Too slow" }.to_string(), "Internet", format!("{:.0} Mbps up, dipping to {:.0}. That's about {:.0} times what your stream needs.", n.avg_mbps, n.low_mbps, ratio)));
            }
            Some(n) => v.push((
                Status::Warn,
                "Not tested".into(),
                "Internet",
                n.error.clone().unwrap_or_default(),
            )),
            None => v.push((
                Status::Unknown,
                if self.scan.is_some() {
                    "Checking"
                } else {
                    "Not tested"
                }
                .to_string(),
                "Internet",
                if self.st.network_test_on_scan {
                    "Tested during the scan.".into()
                } else {
                    "Upload test is turned off in Settings.".into()
                },
            )),
        }
        v
    }

    // -----------------------------------------------------------------------
    // Viewer preview (in Results)

    pub(super) fn test_summary(&self, t: &TestResult) -> Vec<(String, String, Tone)> {
        let mut v = Vec::new();
        match t.gpu_avg {
            Some(g) if g >= 92.0 => v.push((
                format!("Your GPU was maxed out, at {g:.0}% on average."),
                "No room left for the stream encoder.".to_string(),
                Tone::Bad,
            )),
            Some(g) => v.push((
                format!("Your GPU averaged {g:.0}%."),
                "There's room left for the stream encoder.".to_string(),
                Tone::Good,
            )),
            None => v.push((
                "GPU usage couldn't be read on this card.".to_string(),
                "CPU, OBS and heat were still measured.".to_string(),
                Tone::Muted,
            )),
        }
        if t.with_obs && t.output_total > 0 {
            let f = t.output_skipped as f32 / t.output_total as f32;
            if f > 0.001 {
                v.push((
                    format!(
                        "OBS skipped {:.1}% of stream frames, {}.",
                        f * 100.0,
                        if f > 0.0 {
                            format!("about 1 in every {}", (1.0 / f).round() as u32)
                        } else {
                            "none".into()
                        }
                    ),
                    "Viewers would see occasional stutters.".into(),
                    Tone::Warn,
                ));
            } else {
                v.push((
                    "OBS didn't skip any stream frames.".into(),
                    "The encoder kept up the whole time.".into(),
                    Tone::Good,
                ));
            }
        }
        if let (Some(m), Some(d)) = (t.mic_db, t.desktop_db) {
            if m < d - 3.0 {
                v.push((
                    format!(
                        "Your mic was quieter than the game, by about {:.0} dB.",
                        d - m
                    ),
                    analysis::mic_gap_meaning(d - m).into(),
                    Tone::Warn,
                ));
            } else {
                v.push((
                    "Your voice sits above the game audio.".into(),
                    "Viewers will hear you clearly.".into(),
                    Tone::Good,
                ));
            }
        }
        if t.cpu_avg >= 85.0 {
            v.push((
                format!(
                    "Your CPU was nearly maxed out, at {:.0}% on average.",
                    t.cpu_avg
                ),
                "The game and OBS were competing for it.".into(),
                Tone::Bad,
            ));
        }
        if let Some(e) = t.enc_avg {
            if e >= 85.0 {
                v.push((
                    format!("Your encoder chip was {e:.0}% busy on average."),
                    "It's close to its limit, so busy moments can make OBS skip frames.".into(),
                    Tone::Warn,
                ));
            } else {
                v.push((
                    format!("Your encoder chip was {e:.0}% busy on average."),
                    "It has room to spare.".into(),
                    Tone::Good,
                ));
            }
        }
        if let Some(o) = t.outputs.iter().find(|o| o.label == "Stream") {
            let f = o.dropped as f32 / o.total.max(1) as f32;
            v.push((
                format!("You streamed during the test, and your internet dropped {:.2}% of stream frames.", f * 100.0),
                if f < 0.001 { "Your connection handled the stream and recording together.".into() } else { "Your connection struggled while streaming.".into() },
                if f < 0.001 { Tone::Good } else { Tone::Warn },
            ));
        }
        // Every other output (separate recording, plugin outputs, extra streams), side by side.
        let others: Vec<String> = t
            .outputs
            .iter()
            .filter(|o| o.label != "Stream")
            .map(|o| {
                format!(
                    "{}: {:.2}% skipped",
                    o.label,
                    o.dropped as f32 * 100.0 / o.total.max(1) as f32
                )
            })
            .collect();
        if t.outputs.len() > 1 && !others.is_empty() {
            let bad = t
                .outputs
                .iter()
                .any(|o| o.dropped as f32 / o.total.max(1) as f32 > 0.005);
            v.push((
                format!("Each output: {}", others.join(" · ")),
                if bad {
                    "One of them fell behind: see which one above.".into()
                } else {
                    "All of them kept up.".into()
                },
                if bad { Tone::Warn } else { Tone::Good },
            ));
        }
        if !t.encodes_seen.is_empty() {
            v.push((
                format!(
                    "GPU encodes running: {}",
                    t.encodes_seen
                        .iter()
                        .map(|s| format!("{} {} {}", s.app, s.codec, s.res)
                            .trim()
                            .to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "Counted from your graphics driver.".into(),
                Tone::Muted,
            ));
        }
        v
    }
}
