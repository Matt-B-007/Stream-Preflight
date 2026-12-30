// SPDX-License-Identifier: GPL-3.0-or-later
//! Test: the checklist, live readings, test recordings and the viewer preview.

use super::*;
use serde_json::{Value, json};

/// A recording shorter than this says too little to judge.
const AUTO_MIN_SECONDS: f32 = 60.0;

/// Why a recording can't be judged, or None when it can.
fn too_little(seconds: f32, game: bool) -> Option<String> {
    if seconds < AUTO_MIN_SECONDS {
        Some(format!(
            "That recording was {}: too short to judge. Your last result stays.",
            crate::streamwatch::fmt_t(seconds)
        ))
    } else if !game {
        Some("No game ran during that recording, so your last result stays.".into())
    } else {
        None
    }
}

/// Should this recording be measured now? Each one is measured once, also
/// when it runs longer than Preflight measures.
fn auto_step(
    on: bool,
    live: bool,
    busy: bool,
    recording: Option<f32>,
    seen: &mut Option<f32>,
) -> bool {
    let Some(secs) = recording else {
        // Streaming hides the recording's state, so remember it until then.
        if !live {
            *seen = None;
        }
        return false;
    };
    if !on || live {
        return false;
    }
    // Shorter than before: a new recording, started between two looks.
    let same = seen.is_some_and(|s| secs + 0.5 >= s);
    *seen = Some(secs);
    // Something is measuring already, or this one was: leave it.
    !same && !busy
}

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

    pub(super) fn snap_test(&mut self) -> Value {
        let phase = self.test_handle.as_ref().map(|h| h.phase());
        let measuring = matches!(phase, Some(Phase::Measuring));
        let show_done = self.test.is_some() && !self.want_new_test && !measuring;
        if measuring {
            self.snap_test_running()
        } else if show_done {
            self.snap_test_done()
        } else {
            self.snap_test_start(phase)
        }
    }

    pub(super) fn snap_test_start(&self, phase: Option<Phase>) -> Value {
        let elapsed = self
            .test_handle
            .as_ref()
            .and_then(|h| h.state.lock().ok().map(|s| s.elapsed))
            .unwrap_or(0.0);
        let platforms: Vec<String> = if self.st.platforms.is_empty() {
            vec![self.st.platform.name().to_string()]
        } else {
            self.st.platforms.clone()
        };
        let connected = self.obs_connected();
        let (rec_on, stream_on) = self
            .test_handle
            .as_ref()
            .and_then(|h| h.state.lock().ok().map(|s| (s.rec_active, s.stream_active)))
            .unwrap_or((false, false));
        let waiting = matches!(phase, Some(Phase::WaitingForRecord));
        let game_running = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        // The checklist that ticks itself.
        let mut rows: Vec<Value> = Vec::new();
        let tick = |done: bool, watch: bool| {
            if done {
                "done"
            } else if watch {
                "watch"
            } else {
                "wait"
            }
        };
        if connected {
            rows.push(json!({"state": "done", "text": "OBS is connected",
                "sub": format!("OBS {}", self.obs.as_ref().map(|o| o.obs_version.clone()).unwrap_or_default()), "buttons": []}));
        } else {
            let e = self.obs_error.clone().unwrap_or_else(|| {
                "Open OBS with its WebSocket server on. Preflight connects by itself.".into()
            });
            let (l, _) = err_action(&e).unwrap_or(("Show me how", NextAct::ObsHelp));
            rows.push(json!({"state": "watch", "text": "OBS is connected", "sub": e, "buttons": [[l, "err_action"]]}));
        }
        rows.push(match &game_running {
            Some(g) => json!({"state": "done", "text": "Start your game and get into real play", "sub": format!("{g} is running. Menus are too easy on your PC to count."), "buttons": []}),
            None => json!({"state": "watch", "text": "Start your game and get into real play", "sub": "Any game works. Menus are too easy on your PC to count.", "buttons": []}),
        });
        let o = self.obs.clone();
        if !self.show_bw_help
            && let Some(false) = o.as_ref().and_then(|o| o.recording_uses_stream_settings)
        {
            let own_gpu = o
                .as_ref()
                .map(|o| !o.rec_encoder_kind.is_empty() && !o.rec_encoder_kind.contains("CPU"))
                .unwrap_or(false);
            if own_gpu {
                rows.push(json!({"state": "info", "text": "You record with its own encoder",
                    "sub": "Record only measures only the recording. Stream and record measures your real load.",
                    "buttons": [["Use stream and record", "mode_stream"]]}));
            } else {
                let adv = o
                    .as_ref()
                    .map(|o| o.output_mode.eq_ignore_ascii_case("advanced"))
                    .unwrap_or(false);
                rows.push(json!({"state": "warn", "text": "Fix first: recording doesn't use your stream settings",
                    "sub": if adv { "OBS › Settings › Output › Recording › Video Encoder › (Use stream encoder)." } else { "OBS › Settings › Output › Recording Quality › Same as stream." },
                    "buttons": []}));
            }
        }
        if self.show_bw_help {
            for p in &platforms {
                let ok = self.private_ok.contains(p)
                    || (p == "Twitch" && self.st.bandwidth_test_pending);
                let st = if ok { "done" } else { "wait" };
                rows.push(match p.as_str() {
                    "Twitch" => json!({"state": st, "text": "Twitch test mode: add ?bandwidthtest=true to the end of your stream key",
                        "sub": "In OBS › Settings › Stream. Viewers won't see the test stream.",
                        "buttons": if ok { json!([["Copy", "bw_copy"]]) } else { json!([["Copy", "bw_copy"], ["I added it", "bw_added"]]) }}),
                    "YouTube" => json!({"state": st, "text": "YouTube test mode: set the stream to Unlisted",
                        "sub": "YouTube Studio › Create › Go live, then use that stream's key.",
                        "buttons": if ok { json!([]) } else { json!([["It's Unlisted", "yt_unlisted"]]) }}),
                    other => json!({"state": st, "text": format!("{other} has no hidden test mode"),
                        "sub": "This test would go out to your viewers.",
                        "buttons": if ok { json!([]) } else { json!([["Measure my next real stream", "measure_next_stream"], ["Test live anyway", format!("private_ok:{other}")]]) }}),
                });
            }
            rows.push(json!({"state": tick(stream_on, connected && waiting), "text": "Press Start Streaming in OBS", "sub": "", "buttons": []}));
        }
        rows.push(json!({"state": tick(rec_on, connected && waiting), "text": "Press Start Recording in OBS",
            "sub": if self.show_bw_help { "Measuring starts when both are running" } else { "Your usual settings are fine" }, "buttons": []}));
        let still_waiting = waiting && elapsed > 20.0 && !rec_on;
        // Last time in this game.
        let last_time = self.games.iter().find(|g| g.running).and_then(|g| {
            self.st.game_memory.get(&g.name).map(|m| json!({
                "head": format!("Last time in {} ({})", g.name, crate::util::fmt_local(m.time)),
                "text": format!("Smoothness {} · Setup {}. {}", m.smoothness, m.setup, m.verdict),
                "open": if m.open.is_empty() { String::new() } else { format!("Still open then: {}", m.open.iter().take(3).cloned().collect::<Vec<_>>().join("; ")) },
            }))
        });
        let last_rec = self
            .st
            .pending_recordings
            .iter()
            .max_by_key(|r| r.created)
            .map(|r| self.snap_recording(r));
        // A fair before and after.
        let mut quick_notes: Vec<Value> = Vec::new();
        if self.quick_next
            && let Some(prev) = self.prev_test.as_ref().map(|p| p.0.clone())
            && let Some(g) = prev.game_running.clone()
        {
            let now_saved = self.game_file_saved(&g);
            let game_fix = self
                .fixed
                .iter()
                .any(|f| analysis::place_of(f) == analysis::Place::Game);
            if game_fix && prev.settings_saved.is_some() && now_saved == prev.settings_saved {
                quick_notes.push(json!({"tone": "warn", "text": format!("{g} hasn't saved any change since your last test. If you changed something in the game, press Apply (or leave its settings menu) so it saves, then test.")}));
            }
            quick_notes.push(json!({"tone": "soft", "text": format!("For a fair before/after, play the same part of {g} as last time.")}));
        }
        json!({
            "view": "start",
            "auto": self.st.measure_recordings,
            "quick": self.quick_next,
            "stream": self.show_bw_help,
            "twitch": self.show_bw_help && platforms.iter().any(|p| p == "Twitch"),
            "remember": self.st.remember_test,
            "notify": self.st.notify_test_done,
            "sound": self.st.notify_sound,
            "rows": rows,
            "still_waiting": still_waiting,
            "last_time": last_time,
            "last_recording": last_rec,
            "quick_notes": quick_notes,
            "obs_missing": !connected,
            "also": self.also_now.iter().map(|s| json!({
                "name": s.name, "status": s.status,
                "check": s.level == crate::alsorunning::Level::Check,
                "why": crate::alsorunning::explain(s),
            })).collect::<Vec<_>>(),
            "also_checks": self.also_now.iter().filter(|s| s.level == crate::alsorunning::Level::Check).count(),
        })
    }

    pub(super) fn snap_test_running(&self) -> Value {
        let s = self.test_handle.as_ref().and_then(|h| {
            h.state.lock().ok().map(|s| {
                (
                    s.elapsed,
                    s.last.clone(),
                    s.shots,
                    s.target,
                    s.rec_active,
                    s.skipped,
                    s.audio_db,
                    s.audio_heard,
                )
            })
        });
        let (elapsed, last, shots, target, rec_on, skipped, audio_db, audio_heard) = s.unwrap_or((
            0.0,
            None,
            0,
            livetest::TARGET_SECONDS,
            false,
            0,
            None,
            false,
        ));
        let left = (target - elapsed).max(0.0);
        let game = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        let (head, sub) = if left > 0.0 {
            (
                "Keep playing normally".to_string(),
                "Fast motion helps: a fight or a drive is ideal.".to_string(),
            )
        } else if shots < livetest::PREVIEW_SHOTS && !self.auto_test {
            (
                "Keep playing a few seconds more".to_string(),
                format!(
                    "Grabbing frames for the viewer preview ({shots} of {}).",
                    livetest::PREVIEW_SHOTS
                ),
            )
        } else {
            (
                if self.auto_test {
                    "That's enough to judge. Stop when you like.".to_string()
                } else {
                    "All done: stop recording in OBS".to_string()
                },
                "Your results appear as soon as the recording stops.".to_string(),
            )
        };
        let gpu = last.as_ref().and_then(|s| s.gpu);
        let enc = last.as_ref().and_then(|s| s.enc);
        let cpu = last.as_ref().map(|s| s.cpu).unwrap_or(0.0);
        let mut tiles: Vec<Value> = Vec::new();
        let cpu_tile = json!({"label": "CPU", "value": format!("{cpu:.0}%"), "frac": cpu / 100.0,
            "word": if cpu >= 85.0 { "Nearly full" } else { "Plenty spare" }, "good": cpu < 85.0});
        match gpu {
            Some(g) => tiles.push(
                json!({"label": "GPU", "value": format!("{g:.0}%"), "frac": g / 100.0,
                "word": if g >= 92.0 { "Maxed out" } else { "Room to spare" }, "good": g < 92.0}),
            ),
            None => tiles.push(cpu_tile.clone()),
        }
        if let Some(e) = enc {
            tiles.push(
                json!({"label": "Encoder", "value": format!("{e:.0}%"), "frac": e / 100.0,
                "word": if e >= 90.0 { "Very busy" } else { "Keeping up" }, "good": e < 90.0}),
            );
        }
        tiles.push(json!({"label": "Skipped frames", "value": skipped.to_string(), "frac": null,
            "word": if skipped == 0 { "None so far" } else { "OBS is falling behind" }, "good": skipped == 0}));
        match audio_db {
            Some(db) => tiles.push(json!({"label": "Game audio", "value": format!("{db:.0} dB"),
                "frac": ((db + 60.0) / 60.0).clamp(0.0, 1.0),
                "word": if db > -3.0 { "Very loud" } else if db > -40.0 { "Good level" } else { "Very quiet" },
                "good": db <= -3.0 && db > -40.0})),
            None if gpu.is_some() => tiles.push(cpu_tile),
            None => {}
        }
        let busy: Vec<String> = self
            .encoders
            .iter()
            .filter(|e| e.in_use())
            .map(|e| {
                format!(
                    "{}: {}",
                    e.kind,
                    e.use_text().trim_start_matches("In use: ")
                )
            })
            .collect();
        json!({
            "view": "running",
            "own": self.auto_test || self.st.measure_recordings,
            "head": head, "sub": sub,
            "left": mmss(left), "of": mmss(target),
            "frac": (elapsed / target.max(1.0)).clamp(0.0, 1.0),
            "tiles": tiles,
            "encoders": busy.join(" · "),
            "tray": self.tray.is_some(),
            "checklist": [
                {"done": rec_on, "text": "OBS is recording"},
                {"done": game.is_some(), "text": game.as_ref().map(|g| format!("{g} is running")).unwrap_or_else(|| "Game is running".into())},
                {"done": audio_heard, "text": "Game audio heard"},
                {"done": left <= 0.0, "text": if target < 100.0 { "One minute of play" } else { "Two minutes of play" }},
            ],
        })
    }

    pub(super) fn snap_test_done(&mut self) -> Value {
        let Some(t) = self.test.clone() else {
            return Value::Null;
        };
        let bullets = self.test_summary(&t);
        let mut other_enc: Vec<String> = Vec::new();
        for e in &t.encodes_seen {
            if !e.app.to_lowercase().contains("obs") && !other_enc.contains(&e.app) {
                other_enc.push(e.app.clone());
            }
        }
        let causes = crate::alsorunning::causes(&crate::alsorunning::CauseInput {
            moments: &t.moments,
            seen: &t.also,
            streamed: t.streamed,
            desktop_heard: t.desktop_db.is_some(),
            other_encoders: other_enc.clone(),
        });
        let checks = causes
            .iter()
            .filter(|c| c.level == crate::alsorunning::Level::Check)
            .count();
        let bad = bullets.iter().find(|b| b.2 == Tone::Bad).cloned();
        let warn = bullets.iter().find(|b| b.2 == Tone::Warn).cloned();
        // The same words as the Deck; the line under it is Fixes' first item.
        let head = format!("{}.", analysis::ran_text(self.analysis.smoothness));
        let (imp, opt) = self.open_counts();
        let first = fix_order(&self.analysis.issues, &self.st.kept_issues)
            .into_iter()
            .find(|i| !analysis::is_optional(i) && !self.fixed.contains(&i.id));
        let sub = if let Some(i) = first {
            json!({"text": format!("Fix first: {}", lower_first(&i.title)), "tone": "warn"})
        } else if let Some(b) = bad.or(warn) {
            json!({"text": b.0, "tone": "warn"})
        } else if checks > 0 {
            json!({"text": format!("{} around it could be better.", crate::util::count(checks, "thing")), "tone": "warn"})
        } else {
            Value::Null
        };
        let paused = causes
            .iter()
            .find(|c| c.title.contains("download") && c.level == crate::alsorunning::Level::Check)
            .and_then(|_| {
                t.also
                    .iter()
                    .find(|s| {
                        s.kind == crate::alsorunning::Kind::Downloader
                            && s.level == crate::alsorunning::Level::Check
                    })
                    .map(|s| s.name.clone())
            });
        let mode = if t.quick {
            "Quick check"
        } else if t.streamed {
            "Stream and record"
        } else {
            "Record only"
        };
        let open = crate::alsorunning::open_names(&t.also);
        let mut chips = vec![mode.to_string(), crate::streamwatch::fmt_t(t.seconds)];
        if let Some(g) = t.game_running.clone().or_else(|| t.game_guess.clone()) {
            chips.push(g);
        }
        if !open.is_empty() {
            chips.push(format!("Tested with {open} open"));
        }
        let again = match &paused {
            Some(n) => format!("Test again with {n} paused"),
            None => "Test again".to_string(),
        };
        let check_changes = !self.fixed.is_empty() && self.compare.is_none();
        let (primary, secondary) = if check_changes {
            (
                json!(["Check my changes", "check_changes"]),
                json!([again, "test_again"]),
            )
        } else if imp > 0 {
            // Fixing comes before testing again.
            (
                json!([see_fixes(imp), "fixes"]),
                json!([again, "test_again"]),
            )
        } else {
            (
                json!([again, "test_again"]),
                if opt > 0 {
                    json!(["See all fixes", "fixes"])
                } else {
                    json!(["Back to the Deck", "ready"])
                },
            )
        };
        let causes_v: Vec<Value> = causes
            .iter()
            .map(|c| json!({"check": c.level == crate::alsorunning::Level::Check, "title": c.title.trim_end_matches('.'), "body": c.body, "fix": c.fix}))
            .collect();
        // Before and after, when this test checked your changes.
        let compare = self.compare.as_ref().map(|c| {
            let sk = |r: &TestResult| if r.output_total > 0 { r.output_skipped as f32 * 100.0 / r.output_total as f32 } else { 0.0 };
            let (sb, sa) = (sk(&c.before), sk(&c.after));
            let better = c.after_score > c.before_score || sa + 0.3 < sb || maxed_pct(&c.after) + 10.0 < maxed_pct(&c.before);
            let worse = c.after_score < c.before_score || sa > sb + 0.3 || maxed_pct(&c.after) > maxed_pct(&c.before) + 10.0;
            let gpu_gap = (c.before.gpu_avg.unwrap_or(0.0) - c.after.gpu_avg.unwrap_or(0.0)).abs();
            let obs_diff: Vec<String> = match (&c.before.obs_settings, &c.after.obs_settings) {
                (Some(b), Some(a)) => b.changes_to(a),
                _ => Vec::new(),
            };
            let game_saved = c.before.settings_saved.is_some() && c.before.settings_saved != c.after.settings_saved;
            let same_settings = c.before.settings_saved.is_some() && !game_saved && obs_diff.is_empty()
                && !self.fixed.iter().any(|f| analysis::place_of(f) != analysis::Place::Game);
            let not_comparable = same_settings && (gpu_gap > 15.0 || (maxed_pct(&c.before) - maxed_pct(&c.after)).abs() > 25.0);
            let (line, tone) = match (better, worse) {
                _ if not_comparable => ("The two tests look too different to compare. The game didn't save a settings change, so this was probably a lighter or busier part of the game. Play the same spot and check again.", "soft"),
                (true, false) => ("Your changes helped.", "good"),
                (false, true) => ("It got worse after your changes. Check what you changed, or undo it.", "bad"),
                (true, true) => ("Some things got better and some worse.", "soft"),
                _ => ("About the same as before. The change didn't make a measurable difference.", "soft"),
            };
            let mut rows = vec![
                json!(["Smoothness", c.before_score.to_string(), c.after_score.to_string()]),
                json!(["GPU maxed out", format!("{:.0}% of the test", maxed_pct(&c.before)), format!("{:.0}% of the test", maxed_pct(&c.after))]),
            ];
            if c.before.gpu_avg.is_some() || c.after.gpu_avg.is_some() {
                rows.push(json!(["GPU average", c.before.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| "–".into()), c.after.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| "–".into())]));
            }
            rows.push(json!(["Skipped frames (encoding lag)", format!("{sb:.2}%"), format!("{sa:.2}%")]));
            let mut changed: Vec<String> = obs_diff.iter().map(|d| format!("OBS: {d}")).collect();
            if game_saved {
                changed.push(format!("{}: settings saved again", c.after.game_running.clone().unwrap_or_else(|| "Game".into())));
            }
            json!({"line": format!("Your changes, before and after: {}", lower_first(line)), "tone": tone, "rows": rows,
                   "changed": if !changed.is_empty() { format!("Changed between the tests: {}", changed.join(" · ")) }
                              else if c.before.obs_settings.is_some() { "No OBS or game setting changed between the tests.".to_string() } else { String::new() }})
        });
        let preview = match (&self.preview, self.preview_rx.is_some()) {
            (_, true) => json!({"making": true}),
            (Some(p), _) => match p.worst().and_then(|w| w.match_db) {
                Some(db) => {
                    let (h, m) = crate::preview::meaning(db);
                    let worst = p
                        .worst()
                        .and_then(|w| p.pairs.iter().position(|x| x.t_sec == w.t_sec))
                        .unwrap_or(0);
                    let url = |f: &std::path::Path| format!("file://{}", f.to_string_lossy());
                    json!({"head": format!("Viewer preview: {h}."), "meaning": m, "worst": worst,
                           "can_open": t.recording_path.as_ref().is_some_and(|r| std::path::Path::new(r).exists()),
                           "simulated": p.simulated,
                           "pairs": p.pairs.iter().map(|x| json!({
                               "when": crate::streamwatch::fmt_t(x.t_sec),
                               "original": url(&x.original),
                               "viewer": x.viewer.as_deref().map(url),
                               "match": x.match_db.map(|d| crate::preview::meaning(d).0),
                               "aligned": x.aligned,
                           })).collect::<Vec<_>>()})
                }
                None if p.ffmpeg_missing => json!({"missing": true}),
                None if p.error.is_some() => json!({"error": p.error}),
                None => Value::Null,
            },
            _ => Value::Null,
        };
        let recording = t
            .recording_path
            .as_ref()
            .and_then(|p| self.st.pending_recordings.iter().find(|r| &r.path == p))
            .map(|r| self.snap_recording(r));
        // The right-hand card.
        let users = if other_enc.is_empty() {
            "1 (OBS)".to_string()
        } else {
            format!("{} (OBS, {})", other_enc.len() + 1, other_enc.join(", "))
        };
        let skipped_pct = if t.output_total > 0 {
            t.output_skipped as f32 * 100.0 / t.output_total as f32
        } else {
            0.0
        };
        let numbers = if t.streamed {
            let series: Vec<f32> = t
                .moments
                .iter()
                .map(|m| m.obs_tx_kbps as f32)
                .filter(|v| *v > 0.0)
                .collect();
            let avg = if series.is_empty() {
                None
            } else {
                Some(series.iter().sum::<f32>() / series.len() as f32)
            };
            let (d, tot) = t
                .outputs
                .iter()
                .filter(|o| o.label == "Stream")
                .fold((0u64, 0u64), |a, o| (a.0 + o.dropped, a.1 + o.total));
            let dpct = if tot > 0 {
                d as f32 * 100.0 / tot as f32
            } else {
                0.0
            };
            json!({"title": "Upload during the test", "series": series, "stats": [
                ["OBS upload", avg.map(|a| format!("{:.1} Mbps", a / 1000.0)).unwrap_or_else(|| "–".into()), false],
                ["Dropped", format!("{d} · {dpct:.1}%"), dpct >= 0.1],
                ["Skipped", t.output_skipped.to_string(), skipped_pct >= 0.1],
                ["Encoder users", users, !other_enc.is_empty()],
            ], "record_only": false})
        } else {
            json!({"title": "This test", "series": [], "stats": [
                [if t.gpu_avg.is_some() { "GPU average" } else { "CPU average" }, t.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| format!("{:.0}%", t.cpu_avg)), t.gpu_avg.unwrap_or(0.0) >= 92.0],
                ["Skipped", format!("{skipped_pct:.1}%"), skipped_pct >= 0.1],
                ["Game FPS", t.game_fps.map(|f| format!("{f:.0}")).unwrap_or_else(|| "–".into()), false],
                ["Encoder users", users, !other_enc.is_empty()],
            ], "record_only": true})
        };
        json!({
            "view": "done",
            "head": head, "sub": sub, "chips": chips,
            "primary": primary, "secondary": secondary,
            "causes": causes_v,
            "old_test": t.also.is_empty() && t.moments.is_empty(),
            "compare": compare,
            "preview": preview,
            "details": bullets.iter().map(|b| json!({"head": b.0, "meaning": b.1, "tone": tone(b.2)})).collect::<Vec<_>>(),
            "notes": t.notes,
            "recording": recording,
            "numbers": numbers,
        })
    }

    pub(super) fn snap_recording(&self, r: &crate::config::PendingRecording) -> Value {
        let name = std::path::Path::new(&r.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        json!({"path": r.path, "name": name, "size": format!("{:.0} MB", r.size as f64 / 1_048_576.0)})
    }

    pub(super) fn start_test(&mut self, ctx: &Ctx, system_only: bool) {
        self.start_test_as(ctx, system_only, false);
    }

    fn start_test_as(&mut self, ctx: &Ctx, system_only: bool, own_recording: bool) {
        self.test_counter += 1;
        // Every retest is compared with the test before it (same game only),
        // so the before/after shows whether or not "Check my changes" was used.
        if self.prev_test.is_none()
            && let Some(t) = self.test.clone()
        {
            self.prev_test = Some((t, self.analysis.smoothness.unwrap_or(self.analysis.score)));
        }
        self.side_test = None;
        let profiles = crate::games::profiles();
        let mut game_processes: Vec<(String, Vec<String>)> = profiles
            .iter()
            .filter(|p| p.id != "minecraft")
            .map(|p| (p.name.clone(), p.processes.clone()))
            .collect();
        // Games without a profile that Preflight has already found. Minecraft
        // runs as Java, so it only counts when it's actually running.
        game_processes.extend(
            self.games
                .iter()
                .filter(|g| g.auto.is_some() && (!g.id.starts_with("minecraft:") || g.running))
                .map(|g| (g.name.clone(), g.processes.clone())),
        );
        let audio_roles = self
            .obs
            .as_ref()
            .map(|o| {
                o.audio
                    .iter()
                    .map(|a| (a.name.clone(), a.role.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let target_secs = if self.quick_next {
            60.0
        } else {
            livetest::TARGET_SECONDS
        };
        let need_stream = self.show_bw_help && !system_only;
        let cfg = livetest::TestConfig {
            host: self.st.obs_host.clone(),
            port: self.st.obs_port,
            password: self.pw(),
            system_only,
            game_processes,
            audio_roles,
            target_secs,
            need_stream,
            own_recording,
        };
        self.auto_test = own_recording;
        self.auto_drop = false;
        log::info!("Watching for a recording (system only: {system_only})");
        self.fail_banner = None;
        self.test_handle = Some(livetest::start(cfg, ctx.waker()));
    }

    /// "Measure every recording by itself": OBS started recording outside a
    /// test, so measure it. The recording is the user's, never Preflight's.
    pub(super) fn auto_measure_tick(&mut self, ctx: &Ctx) {
        let recording = match &self.watch {
            Some(w) => match w.state.lock() {
                Ok(mut g) => {
                    g.want_recording = self.st.measure_recordings;
                    g.recording
                }
                Err(_) => return,
            },
            None => None,
        };
        // Streaming started too: that's a stream, and it's watched as one.
        if self.auto_test && self.live.is_some() && !self.auto_drop {
            log::info!("A stream started, so this recording isn't measured by itself");
            self.drop_auto_test();
        }
        let step = auto_step(
            self.st.measure_recordings,
            self.live.is_some(),
            self.test_handle.is_some(),
            recording,
            &mut self.auto_seen,
        );
        if step && self.scan.is_none() && self.install_rx.is_none() {
            log::info!("OBS started recording: measuring it");
            let (quick, stream) = (self.quick_next, self.show_bw_help);
            (self.quick_next, self.show_bw_help) = (false, false);
            self.start_test_as(ctx, false, true);
            (self.quick_next, self.show_bw_help) = (quick, stream);
        }
    }

    /// Stops the automatic measurement without a result.
    pub(super) fn drop_auto_test(&mut self) {
        if !self.auto_test {
            return;
        }
        self.auto_drop = true;
        if let Some(h) = &self.test_handle {
            h.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// An automatic measurement ended. Returns it when it can be judged, with
    /// the recording's path taken out: it's the user's file.
    pub(super) fn auto_result(&mut self, ctx: &Ctx, r: TestResult) -> Option<TestResult> {
        self.auto_test = false;
        if std::mem::take(&mut self.auto_drop) {
            return None;
        }
        let game = r.game_running.is_some() || r.game_guess.is_some();
        if let Some(why) = too_little(r.seconds, game) {
            log::info!("The recording wasn't judged: {why}");
            self.toast(ctx, why);
            return None;
        }
        Some(r)
    }

    pub(super) fn stop_watching_if_idle(&mut self) {
        if let Some(h) = &self.test_handle
            && matches!(h.phase(), Phase::WaitingForRecord | Phase::Connecting)
        {
            h.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    pub(super) fn on_test_done(&mut self, ctx: &Ctx, r: TestResult) {
        let mut r = r;
        // With every recording measured, a recording is the user's own even
        // when the Test page was open: never offered for deletion.
        if self.st.measure_recordings {
            r.live_rec_path = r.recording_path.take().or(r.live_rec_path);
        }
        self.name_unknown_game(&mut r);
        if r.obs_settings.is_none() {
            r.obs_settings = self
                .obs
                .as_ref()
                .filter(|o| o.connected)
                .map(|o| o.enc_settings());
        }
        r.encodes_seen = std::mem::take(&mut self.encodes_seen);
        r.mode = if r.streamed { "stream" } else { "record" }.to_string();
        if !r.encodes_seen.is_empty() {
            log::info!(
                "Encodes seen during the test: {}",
                r.encodes_seen
                    .iter()
                    .map(|s| format!("{} {} {}", s.app, s.codec, s.res))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        if let Some(g) = r.game_running.clone() {
            r.settings_saved = self.game_file_saved(&g);
        }
        // Re-read the game's settings soon, so what's shown matches what it saved.
        self.start_poll(ctx);
        if let Some(p) = &r.recording_path {
            let size = r.recording_size.unwrap_or(0);
            self.st.pending_recordings.retain(|x| &x.path != p);
            self.st
                .pending_recordings
                .push(crate::config::PendingRecording {
                    path: p.clone(),
                    size,
                    created: crate::util::unix_now(),
                    remind_after: 0,
                });
            self.st.save();
        }
        self.start_preview(ctx, &r);
        self.test = Some(r.clone());
        self.want_new_test = false;
        self.baseline_findings = self.heavy_findings();
        self.baseline_mic_db = self.obs.as_ref().and_then(|o| o.mic_volume_db());
        self.baseline_obs = self.obs.clone();
        self.recompute();
        self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
        self.fix_idx = 0;
        self.fixed.clear();
        self.skipped.clear();
        self.detected = None;
        self.history.add(history::Entry {
            time: crate::util::unix_now(),
            kind: "test".into(),
            score: self.analysis.score,
            upload_avg: None,
            upload_low: None,
            gpu_avg: r.gpu_avg,
            cpu_avg: Some(r.cpu_avg),
            game: r.game_running.clone().or_else(|| r.game_guess.clone()),
            skipped_pct: if r.output_total > 0 {
                Some(r.output_skipped as f32 * 100.0 / r.output_total as f32)
            } else {
                None
            },
            maxed_pct: Some(maxed_pct(&r)),
            smooth: self.analysis.smoothness,
            setup: Some(self.analysis.setup_score),
        });
        Self::save_game_test(&r);
        // "Check my changes": compare with the test before, only for the same game.
        if let Some((before, before_score)) = self.prev_test.take() {
            let g = |t: &TestResult| t.game_running.clone().or_else(|| t.game_guess.clone());
            if g(&before) == g(&r) {
                let after_score = self.analysis.smoothness.unwrap_or(self.analysis.score);
                self.compare = Some(Compare {
                    before_score,
                    after_score,
                    before,
                    after: r.clone(),
                });
                log::info!(
                    "Check my changes: Smoothness {before_score} -> {after_score}, Setup {}",
                    self.analysis.setup_score
                );
            } else {
                log::info!(
                    "Check my changes: different game ({:?} -> {:?}), no before/after",
                    g(&before),
                    g(&r)
                );
            }
        }
        self.quick_next = false;
        // Remember this game's results, so switching games later shows them.
        if let Some(g) = r.game_running.clone().or_else(|| r.game_guess.clone()) {
            let open: Vec<String> = self
                .analysis
                .issues
                .iter()
                .filter(|i| !self.st.kept_issues.contains(&i.id))
                .map(|i| {
                    i.options
                        .iter()
                        .find(|o| o.suggested)
                        .map(|o| o.name.clone())
                        .unwrap_or_else(|| i.title.clone())
                })
                .collect();
            self.st.game_memory.insert(
                g,
                crate::config::GameMemory {
                    time: crate::util::unix_now(),
                    smoothness: self.analysis.smoothness.unwrap_or(0),
                    setup: self.analysis.setup_score,
                    verdict: self.analysis.verdict.clone(),
                    open,
                },
            );
            self.st.save();
            // The game menu lists this game from now on.
            let _ = self.saved_tests();
        }
        if self.st.notify_test_done {
            ctx.send(WinCmd::Attention);
            self.notify_away(
                ctx,
                "Test finished",
                &format!(
                    "{} Open Preflight to see what to fix.",
                    self.analysis.verdict
                ),
            );
        }
        self.toast(ctx, format!("Test finished · {}", self.analysis.verdict));
    }

    pub(super) fn start_preview(&mut self, ctx: &Ctx, t: &TestResult) {
        // Your own recording: no pictures were taken, so there's no preview.
        if t.preview_shots.is_empty() && self.st.measure_recordings {
            self.preview = None;
            return;
        }
        if t.preview_shots.is_empty() {
            self.preview = Some(crate::preview::build(&[], None, 60.0, None));
            self.auto_clean_recording(ctx);
            return;
        }
        let (tx, rx) = channel();
        let shots = t.preview_shots.clone();
        // A test recording, or the user's own recording that was already running (never deleted).
        let rec = t.recording_path.clone().or_else(|| t.live_rec_path.clone());
        let fps = t.stream_fps.unwrap_or(60.0);
        // The stream's settings, to re-create the viewer picture when the
        // test recording used different (higher-quality) settings.
        let sim = self.obs.as_ref().and_then(|o| {
            let (w, h) = o.output_res?;
            let rc = o.rec_rate_control.to_uppercase();
            let hq = (matches!(rc.as_str(), "CQP" | "CRF" | "ICQ" | "CQVBR" | "LOSSLESS")
                && o.rec_cq.map(|q| q <= 22).unwrap_or(true))
                || o.rec_bitrate_kbps.map(|b| b >= 20000).unwrap_or(false);
            Some(crate::preview::StreamSim {
                bitrate_kbps: o.bitrate_kbps?,
                width: w,
                height: h,
                fps: o.fps.unwrap_or(fps),
                recording_differs: o.recording_uses_stream_settings == Some(false),
                recording_high_quality: hq,
            })
        });
        let c = ctx.clone();
        std::thread::spawn(move || {
            let p = crate::preview::build(&shots, rec.as_deref(), fps, sim.as_ref());
            let _ = tx.send(p);
            c.request_repaint();
        });
        self.preview = None;
        self.preview_rx = Some(rx);
    }

    /// Open fixes (not kept by the user): (important, optional).
    /// (to fix, optional): not hidden with "Don't suggest again", and not already changed this session.
    /// Reads "Also running" every 3 seconds while the Start a test screen
    /// is showing. Program names only; the work runs on the poll thread.
    pub(super) fn poll_also(&mut self, ctx: &Ctx, now: f64) {
        if let Some(rx) = &self.also_rx
            && let Ok((procs, audio, net)) = rx.try_recv()
        {
            self.also_rx = None;
            let (mut rx_kbps, mut tx_kbps) = (0u32, 0u32);
            if let Some((r, t)) = net {
                if let Some((pr, pt, at)) = self.also_net {
                    let dt = (now - at).max(0.5) as f32;
                    rx_kbps = (r.saturating_sub(pr) as f32 * 8.0 / 1000.0 / dt) as u32;
                    tx_kbps = (t.saturating_sub(pt) as f32 * 8.0 / 1000.0 / dt) as u32;
                }
                self.also_net = Some((r, t, now));
            }
            let game = self.current_game().unwrap_or_default().to_lowercase();
            let audio = audio
                .into_iter()
                .filter(|a| game.is_empty() || !game.contains(a.as_str()))
                .collect();
            self.also_now = crate::alsorunning::scan(&crate::alsorunning::Now {
                procs,
                audio,
                rx_kbps,
                tx_kbps,
                obs_tx_kbps: 0,
            });
        }
        let measuring = self
            .test_handle
            .as_ref()
            .is_some_and(|h| h.phase() == Phase::Measuring);
        let showing = self.screen == Screen::TestAndFixes && self.step == STEP_TEST && !measuring;
        if !showing || self.also_rx.is_some() || now < self.also_next {
            if showing {
                ctx.repaint_in((((self.also_next - now).max(0.1)) * 1000.0) as u64);
            }
            return;
        }
        self.also_next = now + 3.0;
        let (tx, rx) = channel::<AlsoReading>();
        let c = ctx.clone();
        let job: SysJob = Box::new(move |sys| {
            let procs = crate::hardware::running_process_names(sys);
            let audio = crate::alsorunning::playing_audio();
            let net = crate::alsorunning::net_bytes();
            let _ = tx.send((procs, audio, net));
            c.request_repaint();
        });
        let job = match &self.poll_worker {
            Some(w) => w.send(job).err().map(|e| e.0),
            None => Some(job),
        };
        if let Some(job) = job
            && let Some(w) = sys_worker()
        {
            let _ = w.send(job);
            self.poll_worker = Some(w);
        }
        self.also_rx = Some(rx);
    }
}

pub(super) fn mmss(secs: f32) -> String {
    let s = secs.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_recording_is_measured_once() {
        let mut seen = None;
        assert!(!auto_step(false, false, false, Some(3.0), &mut seen));
        assert!(auto_step(true, false, false, Some(3.0), &mut seen));
        // Still the same one, also after measuring stopped at 10 minutes.
        assert!(!auto_step(true, false, true, Some(6.0), &mut seen));
        assert!(!auto_step(true, false, false, Some(700.0), &mut seen));
        // Paused: its clock stands still.
        assert!(!auto_step(true, false, false, Some(700.0), &mut seen));
        // Stopped, then a new one.
        assert!(!auto_step(true, false, false, None, &mut seen));
        assert!(auto_step(true, false, false, Some(2.0), &mut seen));
        // Restarted between two looks.
        assert!(!auto_step(true, false, false, Some(50.0), &mut seen));
        assert!(auto_step(true, false, false, Some(1.0), &mut seen));
    }

    #[test]
    fn a_recording_beside_a_stream_or_a_test_is_left_alone() {
        let mut seen = None;
        assert!(!auto_step(true, true, false, None, &mut seen));
        assert!(!auto_step(true, false, true, Some(3.0), &mut seen));
        // The test ends while it still records: not measured again.
        assert!(!auto_step(true, false, false, Some(130.0), &mut seen));
    }

    #[test]
    fn short_or_gameless_recordings_give_no_verdict() {
        assert!(too_little(20.0, true).is_some());
        assert!(too_little(300.0, false).is_some());
        assert_eq!(too_little(61.0, true), None);
    }
}
