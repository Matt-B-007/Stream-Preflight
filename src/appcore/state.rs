// SPDX-License-Identifier: GPL-3.0-or-later
//! The app's state: how it starts, and the answer worked out again.

use super::*;

// ---------------------------------------------------------------------------
// Shared pieces

/// Share of a test's GPU samples at 95% or more, in percent.
pub(super) fn maxed_pct(t: &TestResult) -> f32 {
    let v: Vec<f32> = t.samples.iter().filter_map(|s| s.gpu).collect();
    if v.is_empty() {
        0.0
    } else {
        v.iter().filter(|g| **g >= 95.0).count() as f32 * 100.0 / v.len() as f32
    }
}

/// One clear action for a problem message, when there is one.
pub(super) fn err_action(e: &str) -> Option<(&'static str, NextAct)> {
    let l = e.to_lowercase();
    if l.contains("password") || l.contains("rejected") || l.contains("authentication") {
        Some(("Enter the OBS password", NextAct::ObsSettings))
    } else if l.contains("couldn't reach obs")
        || l.contains("not running")
        || l.contains("websocket")
        || l.contains("open obs")
        || l.contains("connection refused")
    {
        Some(("Show me how", NextAct::ObsHelp))
    } else if l.contains("speed-test") || l.contains("upload test") {
        Some(("What to do", NextAct::Screen(Screen::Help)))
    } else {
        None
    }
}

impl App {
    pub fn new(ctx: &Ctx, menu_added: bool) -> Self {
        // No settings file yet means a new install: the tour starts after setup.
        let new_install = !Settings::path().exists();
        let mut st = Settings::load();
        if new_install {
            st.tour_pending = true;
        }
        undo::clean_leftovers(&mut st);
        // A beta build looks for betas until the user decides otherwise.
        if crate::update::is_beta_version(crate::util::VERSION) && !st.updates_beta_set {
            st.updates_beta = true;
        }
        crate::doh::ENABLED.store(st.dns_fallback, std::sync::atomic::Ordering::Relaxed);
        let password = if st.obs_remember_password {
            crate::config::load_secret().unwrap_or_default()
        } else {
            String::new()
        };
        let now = crate::util::unix_now();
        let show_popup = st.remind_delete_recording
            && st.pending_recordings.iter().any(|p| p.remind_after <= now);
        // Always open on Home: nothing is locked behind a welcome.
        let screen = Screen::Deck;
        let pending_crashes = crate::logger::pending_crashes().len();
        // The last kind of test picked (a quick check only follows a change).
        let last_stream_record = st.last_test == "stream_record";
        let mut app = Self {
            st,
            password,
            screen,
            connect_at: None,
            measure_pinged: false,
            live_alert_level: 0,
            live_alert_at: -1000.0,
            obs_proc: None,
            storage_sizes: None,
            command_query: String::new(),
            saved_list: Vec::new(),
            poll_worker: None,
            game_tests: std::collections::HashMap::new(),
            step: STEP_TEST,
            hw: None,
            monitors: Vec::new(),
            games: Vec::new(),
            obs: None,
            obs_error: None,
            other_recorders: Vec::new(),
            net: None,
            test: None,
            test_handle: None,
            auto_test: false,
            auto_drop: false,
            auto_seen: None,
            watch_retry_at: 0.0,
            want_new_test: false,
            analysis: std::rc::Rc::new(Analysis::default()),
            scan: None,
            first_scan_done: false,
            last_scan: None,
            poll: None,
            poll_next: 0.0,
            fix_queue: Vec::new(),
            fix_idx: 0,
            fixed: Vec::new(),
            skipped: Vec::new(),
            detected: None,
            detected_at: 0.0,
            obs_differs_since: None,
            lint_next: 0.0,
            lint_seen: Default::default(),
            problem_shown: String::new(),
            obs_shown: None,
            passes: 0,
            passes_slow: 0,
            pass_max_ms: 0,
            picks: Default::default(),
            confirm: None,
            fleet: Default::default(),
            encoders: Vec::new(),
            enc_watch: None,
            enc_next: 0.0,
            encodes_seen: Vec::new(),
            private_ok: Default::default(),
            optional_ok: false,
            show_bw_help: last_stream_record,
            prev_test: None,
            compare: None,
            tree_pf_open: true,
            settings_tab: 0,
            pairing: None,
            pairing_kind: "",
            pair_code_input: String::new(),
            pair_offer: false,
            pair_try: false,
            pair_status: String::new(),
            side_measure: None,
            side_monitor: None,
            side_at: 0.0,
            side_test: None,
            test_counter: 0,
            reading_hist: Default::default(),
            reading_at: 0.0,
            tray: None,
            tray_tried: false,
            hidden: false,
            quitting: false,
            can_hide: true,
            start_hidden: std::env::args().any(|a| a == "--tray"),
            tray_hint_shown: false,
            flag_question: false,
            flag_real: false,
            queued_fix_action: None,
            go_ready: false,
            help_open: None,
            quick_next: false,
            kept_game: None,
            switch_dismissed: None,
            fps_ask_open: false,
            baseline_findings: BTreeSet::new(),
            baseline_mic_db: None,
            baseline_obs: None,
            tick_dnd: false,
            tick_title: false,
            preflight_done: false,
            returning: false,
            history: History::load(),
            selftests: Vec::new(),
            report: None,
            fail_banner: None,
            update_rx: None,
            update_result: None,
            whats_new_open: false,
            shortcuts_open: false,
            tour: None,
            update_notified: false,
            install: None,
            install_rx: None,
            conn_rx: None,
            toast: None,
            crash_notice: crate::logger::unclean_last_time(),
            show_recording_popup: show_popup,
            recording_popup: None,
            detected_more: Vec::new(),
            confirm_clear: false,
            preview: None,
            preview_rx: None,
            watch: None,
            live: None,
            poll_sig: String::new(),
            poll_full_at: 0.0,
            own_usage: None,
            own_sys: None,
            own_next: 0.0,
            stream_notice: None,
            streams: Vec::new(),
            stream_sums: Vec::new(),
            stream_sel: 0,
            also_now: Vec::new(),
            also_next: 0.0,
            also_rx: None,
            also_net: None,
            clock: 0.0,
        };
        // Said once: the notice from the log covers the same crash.
        if pending_crashes > 0 && app.crash_notice.is_none() {
            app.fail_banner = Some("Preflight closed unexpectedly last time.".into());
        }
        app.set_streams(crate::streamwatch::past_streams());
        // Your last test is still there after a restart.
        app.test = app.newest_saved_test();
        // A brand-new user's first test is the 1-minute one.
        if app.test.is_none() {
            app.quick_next = true;
        }
        app.recompute();
        app.start_watch(ctx);
        app.start_scan(ctx.clone(), true);
        if menu_added {
            app.toast = Some(undo::Toast {
                msg: "Added Preflight to your app menu".into(),
                until: 6.0,
                undo: None,
                note: None,
            });
        }
        app
    }

    // -----------------------------------------------------------------------
    // Analysis helpers

    pub(super) fn recompute(&mut self) {
        self.sync_kept();
        // One setup for all games: combine every game's saved test.
        let tests = self.saved_tests();
        self.fleet = crate::fleet::combine(&tests, &self.games, self.obs.as_ref());
        self.st.fleet_motion = if self.fleet.tested.len() > 1 {
            self.fleet.motion.clone()
        } else {
            String::new()
        };
        self.st.fleet_busy = self.fleet.tested.len() > 1 && self.fleet.busy;
        let t = self.adjusted_test();
        let gc = self.gpu_changed();
        self.analysis = std::rc::Rc::new(analysis::analyze_all(&analysis::Ctx {
            st: &self.st,
            hw: self.hw.as_ref(),
            games: &self.games,
            obs: self.obs.as_ref(),
            net: self.net.as_ref(),
            test: t.as_ref(),
            gpu_changed: gc,
            past: self.past_upload(),
        }));
        // For the tray icon, also when Preflight later runs tray-only.
        self.st.last_fix_count = self.open_counts().0 as u32;
    }

    /// The last stream, when it dropped frames to the internet. Only the last
    /// one counts, so a clean stream clears it; a month-old one says little.
    fn past_upload(&self) -> Option<analysis::PastUpload> {
        let (l, p) = (self.streams.first()?, self.stream_sums.first()?);
        let recent = crate::util::unix_now() - l.started_at < 30 * 86400;
        let fits = p.advice.iter().find_map(|a| a.kbps)?;
        (recent && p.duration >= 300.0).then(|| analysis::PastUpload {
            set_kbps: l.target_kbps.unwrap_or(p.avg_kbps as u32),
            fits_kbps: fits,
            dropped: p.net_frac,
        })
    }

    /// The fix for a bitrate that's too high, if there is one.
    pub(super) fn bitrate_issue(&self) -> Option<&Issue> {
        self.analysis.issues.iter().find(|i| {
            matches!(
                i.id.as_str(),
                "bitrate_past" | "bitrate_platform" | "bitrate_network"
            )
        })
    }

    /// The bitrate to change to, when the one in OBS is too high.
    pub(super) fn bitrate_goal(&self) -> Option<u32> {
        let i = self.bitrate_issue()?;
        let o = i.options.iter().find(|o| o.suggested)?;
        // "Lower to 4500 kbps", "4500 kbps at 1080p"
        o.name.split_whitespace().find_map(|w| w.parse().ok())
    }

    pub(super) fn signature(&self) -> String {
        let obs = self.obs.as_ref().map(|o| o.signature()).unwrap_or_default();
        let games: Vec<String> = self
            .games
            .iter()
            .filter(|g| g.relevant())
            .map(|g| {
                format!(
                    "{}:{:?}",
                    g.id,
                    g.findings
                        .iter()
                        .map(|f| (&f.label, &f.value))
                        .collect::<Vec<_>>()
                )
            })
            .collect();
        format!("{obs}#{}#{}", games.join(";"), self.st.monitor_hz)
    }

    pub(super) fn toast(&mut self, ctx: &Ctx, s: impl Into<String>) {
        // While Undo is still offered, a new message is shown beside it rather
        // than ending the offer early.
        if let Some(t) = self.toast.as_mut()
            && t.undo.is_some()
        {
            t.note = Some(s.into());
            return;
        }
        self.toast = Some(undo::Toast {
            msg: s.into(),
            until: ctx.time() + 4.0,
            undo: None,
            note: None,
        });
    }
}
