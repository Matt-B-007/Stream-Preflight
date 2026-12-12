// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window's buttons do: every click arrives here as a name and an
//! argument, from the QML.

use super::*;

impl App {
    /// One action from the window.
    pub fn act(&mut self, ctx: &Ctx, name: &str, arg: &str) {
        let on = arg == "true" || arg == "on" || arg == "1";
        match name {
            // ---- Getting around
            "nav" => self.nav(arg),
            "settings_tab" => {
                self.settings_tab = arg.parse().unwrap_or(0);
                self.go(Screen::Settings);
            }
            "next" => {
                if let Some((_, a)) = self.next_button() {
                    self.do_act(ctx, a);
                }
            }
            "game" => self.show_game(arg),
            "style" => {
                if let Some(s) = parse_style(arg) {
                    self.st.apply_style(s);
                    self.on_style_changed(ctx);
                }
            }
            "cmd_query" => self.command_query = arg.to_string(),
            "cmd" => {
                if let Some((_, c)) = arg
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| flow::COMMANDS.get(i))
                {
                    self.run_cmd(*c);
                }
            }
            // ---- Deck and Get started
            "fixes" => self.do_act(ctx, NextAct::Step(3)),
            "setup" => self.go(Screen::Results),
            "arm_test" => self.do_act(ctx, NextAct::ArmTest),
            "ready" => self.do_act(ctx, NextAct::Step(4)),
            "pick_style" => self.home_act(HomeAct::PickStyle),
            "connect_obs" => self.home_act(HomeAct::ConnectObs),
            "games" => self.home_act(HomeAct::Games),
            "first_test" => self.do_act(ctx, NextAct::Step(2)),
            "hide_getstarted" => {
                self.st.hints_seen.push("getstarted_hidden".into());
                self.st.save();
            }
            "get_started_done" => {
                if self.st.obs_remember_password
                    && !self.password.is_empty()
                    && self.obs_connected()
                {
                    crate::config::save_secret(&self.password);
                }
                if self.setup_page == SetupPage::HowYouStream
                    && !self.st.hints_seen.iter().any(|h| h == "picked_style")
                {
                    self.st.hints_seen.push("picked_style".into());
                }
                self.st.save();
                self.screen = Screen::Home;
                self.start_poll(ctx);
            }
            "get_started_back" => self.screen = Screen::Home,
            "default_style" => {
                if let Some(s) = parse_style(arg) {
                    self.st.apply_style(s);
                    self.st.default_style = s;
                    self.on_style_changed(ctx);
                }
            }
            "platform" => {
                // "Twitch:on"
                let (p, v) = arg.split_once(':').unwrap_or((arg, "on"));
                self.set_platform(p, v == "on");
            }
            // ---- Connecting to OBS
            "password" => {
                self.password = arg.trim().to_string();
                self.connect_soon(self.clock);
            }
            "connect_now" => self.connect_now(ctx),
            "host" => {
                self.st.obs_host = arg.trim().to_string();
                self.st.save();
                self.connect_soon(self.clock);
            }
            "port" => {
                if let Ok(p) = arg.trim().parse() {
                    self.st.obs_port = p;
                    self.st.save();
                    self.connect_soon(self.clock);
                }
            }
            "err_action" => {
                let e = self.obs_error.clone().unwrap_or_default();
                let a = err_action(&e).map(|x| x.1).unwrap_or(NextAct::ObsHelp);
                self.do_act(ctx, a);
            }
            // ---- Test
            "mode" => self.choose_test(match arg {
                "stream" => "stream_record",
                "quick" => "quick",
                _ => "full",
            }),
            "quick" => self.choose_test(if on { "quick" } else { "full" }),
            "remember" => {
                self.st.remember_test = on;
                if !on {
                    self.st.last_test = "full".into();
                }
                self.st.save();
            }
            "notify" => {
                self.st.notify_test_done = on;
                self.st.save();
            }
            "sound" => {
                self.st.notify_sound = on;
                self.st.save();
            }
            "bw_copied" => self.toast(
                ctx,
                "Copied. Paste it at the very end of your stream key in OBS.",
            ),
            "bw_added" => {
                self.st.bandwidth_test_pending = true;
                self.st.save();
                log::info!("User added the Twitch bandwidth-test flag for a stream + record test");
            }
            "yt_unlisted" => {
                self.private_ok.insert("YouTube".into());
            }
            "private_ok" => {
                self.private_ok.insert(arg.to_string());
            }
            "measure_next_stream" => {
                self.st.measure_next_stream = true;
                self.st.save();
                self.show_bw_help = false;
                self.toast(ctx, "OK. Preflight will measure your stream and recording together during your next real stream.");
            }
            "stop_test" => {
                if let Some(h) = &self.test_handle {
                    h.stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            "tray" => self.do_act(ctx, NextAct::ToTray),
            "system_test" => {
                self.stop_watching_if_idle();
                self.test_handle = None;
                self.want_new_test = true;
                self.start_test(ctx, true);
            }
            "test_again" => {
                self.quick_next = self.st.last_test == "quick";
                self.show_bw_help = self.st.last_test == "stream_record";
                self.want_new_test = true;
                self.watch_retry_at = 0.0;
            }
            "stream_record_now" => {
                self.choose_test("stream_record");
                self.want_new_test = true;
                self.watch_retry_at = 0.0;
            }
            "check_changes" => self.check_changes(ctx),
            "first_hint_ok" => {
                self.st.hints_seen.push("first_test".into());
                self.st.save();
            }
            "see_preview" => self.go(Screen::Results),
            "preview_open" => {
                if let Some(p) = self.test.as_ref().and_then(|t| t.recording_path.clone()) {
                    crate::preview::open_in_player(&p);
                }
            }
            "preview_retry" => {
                if let Some(t) = self.test.clone() {
                    self.start_preview(ctx, &t);
                }
            }
            "preview_report" => {
                let i: usize = arg.parse().unwrap_or(0);
                let db = self
                    .preview
                    .as_ref()
                    .and_then(|p| p.pairs.get(i))
                    .and_then(|x| x.match_db);
                self.open_report(format!(
                    "Viewer preview: moment {} matched at {:?} dB",
                    i + 1,
                    db.map(|d| d.round())
                ));
            }
            // ---- Test recordings
            "rec_delete" => {
                self.delete_recording(ctx, arg);
                self.close_recording_popup(arg);
            }
            "rec_keep" => {
                self.st.pending_recordings.retain(|x| x.path != arg);
                self.st.save();
                self.close_recording_popup(arg);
            }
            "rec_later" => {
                self.show_recording_popup = false;
                self.recording_popup = None;
            }
            // ---- Banners and toasts
            "flag_real" => {
                self.flag_question = false;
                self.flag_real = true;
                self.st.bandwidth_test_pending = false;
                self.st.save();
                log::info!(
                    "Forgotten-flag check: user says the stream is real and the flag is removed"
                );
            }
            "flag_test" => {
                self.flag_question = false;
                log::info!("Forgotten-flag check: user says it's a test stream");
            }
            "flag_removed" => {
                self.st.bandwidth_test_pending = false;
                self.st.save();
                log::info!("User confirmed removing the bandwidth-test flag");
            }
            "fail_report" => {
                if let Some(m) = self.fail_banner.take() {
                    self.open_report(m);
                }
            }
            "fail_fix" => {
                if let Some(m) = self.fail_banner.take()
                    && let Some((_, a)) = err_action(&m)
                {
                    self.do_act(ctx, a);
                }
            }
            "fail_dismiss" => self.fail_banner = None,
            "stream_see" => {
                self.stream_notice = None;
                self.stream_sel = 0;
                self.go(Screen::PostFlight);
            }
            "stream_dismiss" => self.stream_notice = None,
            "crash_report" => {
                self.open_report("Preflight closed unexpectedly last time");
                self.crash_notice = None;
            }
            "crash_dismiss" => self.crash_notice = None,
            "toast_undo" => self.run_undo(ctx),
            "toast_close" => self.finish_toast(),
            // ---- Fixes
            "fix" => {
                self.fix_act(ctx, arg);
                // The last one done and nothing important skipped: back to the Deck.
                if self.screen == Screen::Preflight
                    && self.step == 3
                    && arg != "report"
                    && self.fixes_finished()
                {
                    self.set_step(4);
                }
            }
            "toggle_fix_list" => self.show_all_fixes = !self.show_all_fixes,
            // ---- Ready to go live
            "ack" => {
                if !self.st.go_kept.iter().any(|x| x == arg) {
                    self.st.go_kept.push(arg.to_string());
                    self.st.save();
                }
            }
            "tick" => match arg {
                "dnd" => self.tick_dnd = !self.tick_dnd,
                "title" => self.tick_title = !self.tick_title,
                "bw" => {
                    self.st.bandwidth_test_pending = false;
                    self.st.save();
                }
                _ => {}
            },
            "review" => self.review_skipped(),
            // ---- Setup
            "rescan" => {
                self.net = None;
                self.start_scan(ctx.clone(), true);
            }
            "fix_this" => {
                self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
                self.fix_idx = self.fix_queue.iter().position(|i| i.id == arg).unwrap_or(0);
                self.optional_ok = true;
                self.detected = None;
                self.go(Screen::Preflight);
                self.step = 3;
            }
            "unkeep" => {
                self.st.kept_issues.retain(|k| k != arg);
                self.st.save();
                self.recompute();
            }
            "copied_setup" => self.toast(ctx, "Copied. Paste it into Discord or anywhere."),
            // ---- History
            "stream_sel" => self.stream_sel = arg.parse().unwrap_or(0),
            "save_setup" => {
                let name = arg.trim();
                if !name.is_empty() {
                    let s = history::SavedSetup {
                        name: name.to_string(),
                        time: crate::util::unix_now(),
                        score: self.analysis.score,
                        style: self.st.style_name().into(),
                        output: self.analysis.current_output.clone(),
                        encoder: self
                            .obs
                            .as_ref()
                            .map(|o| o.encoder_kind.clone())
                            .unwrap_or_default(),
                        notes: self
                            .test
                            .as_ref()
                            .map(|t| {
                                format!(
                                    "GPU avg {:?}, CPU avg {:.0}%",
                                    t.gpu_avg.map(|g| g.round()),
                                    t.cpu_avg
                                )
                            })
                            .unwrap_or_default(),
                    };
                    self.history.save_setup(s);
                }
            }
            "report_stream" => self.report_stream(),
            // ---- Settings
            "set" => self.set_setting(arg),
            "unkeep_go" => {
                self.st.go_kept.retain(|x| x != arg);
                self.st.save();
            }
            "unhide" => {
                if let Ok(i) = arg.parse::<usize>()
                    && i < self.st.hidden_options.len()
                {
                    self.st.hidden_options.remove(i);
                    self.st.save();
                    self.recompute();
                }
            }
            "delete_recordings" => {
                for p in self.st.pending_recordings.clone() {
                    let _ = std::fs::remove_file(&p.path);
                }
                self.st.pending_recordings.clear();
                self.st.save();
                self.toast(ctx, "Test recordings deleted");
            }
            "open_data" => crate::report::open_folder(&crate::util::dirs().data),
            "clear_history" => self.confirm_clear = true,
            "clear_no" => self.confirm_clear = false,
            "clear_yes" => {
                let d = crate::util::dirs();
                let stash = undo::stash(
                    &crate::history::History::files(),
                    &[&d.streams, &d.previews],
                );
                self.history.clear();
                if let Some(stash) = stash {
                    self.toast_undo(ctx, "History cleared", undo::Undo::History { stash });
                }
                self.set_streams(Vec::new());
                self.preview = None;
                self.confirm_clear = false;
            }
            "forget_password" => {
                let undo = undo::Undo::Password {
                    pw: std::mem::take(&mut self.password),
                    remembered: self.st.obs_remember_password,
                };
                crate::config::forget_secret();
                self.st.obs_remember_password = false;
                self.st.save();
                self.toast_undo(ctx, "OBS password forgotten", undo);
            }
            "check_updates" => self.run_cmd(flow::Cmd::CheckUpdates),
            "q_game" => {
                self.st.set_q_game_stream(arg.parse().unwrap_or(1));
                self.st.save();
                self.on_style_changed(ctx);
            }
            "q_fps" => {
                self.st.set_q_fps_visuals(arg.parse().unwrap_or(1));
                self.st.save();
                self.on_style_changed(ctx);
            }
            "monitor" => {
                if let Some(m) = self.monitors.iter().find(|m| m.name == arg).cloned() {
                    self.st.monitor_name = m.name.clone();
                    self.st.monitor_hz = m.max_hz.max(m.current_hz);
                    self.st.monitor_auto = true;
                    self.st.save();
                    self.recompute();
                }
            }
            "monitor_hz" => {
                if let Ok(hz) = arg.parse() {
                    self.st.monitor_hz = hz;
                    self.st.monitor_auto = false;
                    self.st.save();
                    self.recompute();
                }
            }
            "switch_test" => {
                // A fresh test for the new game: no before/after with the old one.
                if let Some(r) = self
                    .games
                    .iter()
                    .find(|g| g.running)
                    .map(|g| g.name.clone())
                {
                    self.show_game(&r);
                    self.want_new_test = true;
                    self.quick_next = false;
                    self.watch_retry_at = 0.0;
                    self.returning = false;
                    if self.screen != Screen::Preflight {
                        self.go(Screen::Preflight);
                    }
                    self.set_step(2);
                }
            }
            "switch_show" => {
                if let Some(r) = self
                    .games
                    .iter()
                    .find(|g| g.running)
                    .map(|g| g.name.clone())
                {
                    self.show_game(&r);
                    // Picked on purpose: don't nag about the game that's running.
                    self.switch_dismissed = Some(r);
                }
            }
            "switch_keep" => {
                self.switch_dismissed = self
                    .games
                    .iter()
                    .find(|g| g.running)
                    .map(|g| g.name.clone())
            }
            "quick_recheck" => {
                self.returning = false;
                self.step = 2;
                self.start_scan(ctx.clone(), true);
            }
            "update_skip" => {
                if let Some(Ok(u)) = &self.update_result {
                    self.st.skipped_version = u.latest.clone();
                    self.st.save();
                    log::info!("Skipping version {}", u.latest);
                }
            }
            "self_test" => {
                self.selftests = report::self_test(&report::SelfTestInput {
                    hw: self.hw.as_ref(),
                    games: &self.games,
                    obs: self.obs.as_ref(),
                    obs_error: self.obs_error.as_deref(),
                    net: self.net.as_ref(),
                });
            }
            "open_reports" => report::open_folder(&crate::util::dirs().reports),
            "open_url" => {
                // Only Preflight's own pages.
                if arg.starts_with("https://github.com/Matt-B-007/Stream-Preflight") {
                    crate::util::run_and_forget(std::process::Command::new("xdg-open").arg(arg));
                }
            }
            "pc_role" => {
                self.st.pc_role = arg.to_string();
                self.st.two_pc_asked = true;
                if self.role() == crate::twopc::Role::One && self.st.paired {
                    self.unpair();
                }
                self.st.save();
                self.recompute();
            }
            "pair_code" => {
                self.pair_code_input = arg.to_string();
                self.pair_now(ctx);
            }
            "pair" => self.pair_now(ctx),
            "unpair" => {
                let undo = undo::Undo::Pair {
                    secret: crate::config::load_pair_secret(),
                    name: self.st.paired_name.clone(),
                };
                self.unpair();
                self.toast_undo(ctx, "Unpaired", undo);
            }
            // ---- Help and dialogs
            "help_open" => {
                self.help_open = arg.parse().ok();
                self.go(Screen::Help);
            }
            "help_toggle" => {
                let i = arg.parse().ok();
                self.help_open = if self.help_open == i { None } else { i };
            }
            "open_report" => self.open_report(arg),
            // The preview is rebuilt when you finish typing, not on every key.
            "report_summary" => {
                if let Some(r) = &mut self.report {
                    r.summary = arg.to_string();
                    r.dirty = true;
                }
            }
            "report_note" => {
                if let Some(r) = &mut self.report {
                    r.note = arg.to_string();
                    r.dirty = true;
                }
            }
            "report_copied" => {
                if let Some(r) = &mut self.report {
                    r.copied = true;
                }
            }
            "report_logs" => report::open_folder(&crate::util::dirs().logs),
            "report_open" => {
                if let Some(p) = self.report.as_ref().and_then(|r| r.saved.clone()) {
                    report::open_file(&p);
                }
            }
            "report_github" => {
                if let Some(r) = &mut self.report {
                    r.github_confirm = on;
                }
            }
            "report_github_go" => {
                self.save_report();
                if let Some(r) = &mut self.report
                    && r.saved.is_some()
                {
                    r.github_confirm = false;
                    let url = super::help::issue_url(&r.summary);
                    crate::util::run_and_forget(std::process::Command::new("xdg-open").arg(url));
                }
            }
            "report_save" => self.save_report(),
            "report_show" => {
                if let Some(p) = self.report.as_ref().and_then(|r| r.saved.clone()) {
                    crate::report::show_file(&p);
                }
            }
            "report_close" => self.report = None,
            "whats_new" => self.whats_new_open = on,
            "shortcuts" => self.shortcuts_open = on,
            "tour" => {
                self.tour = match arg {
                    "next" => self.tour.map(|i| i + 1).filter(|i| *i < flow::TOUR.len()),
                    "start" => Some(0),
                    _ => None,
                };
                if self.tour.is_none() {
                    self.st.tour_pending = false;
                    self.st.save();
                }
            }
            "inflight_auto" => {
                self.st.inflight_auto = on;
                self.st.save();
            }
            // ---- The window
            "close_requested" => ctx.request_close(),
            "focus" => ctx.set_focused(on),
            "minimized" => ctx.set_minimized(on),
            "quit" => {
                self.quitting = true;
                ctx.send(WinCmd::Close);
            }
            _ => log::warn!("Unknown window action: {name}"),
        }
    }

    fn nav(&mut self, to: &str) {
        match to {
            "deck" => self.go(Screen::Home),
            "test" | "fixes" => {
                self.tree_pf_open = true;
                if self.screen != Screen::Preflight {
                    self.go(Screen::Preflight);
                }
                self.returning = false;
                self.set_step(if to == "test" { 2 } else { 3 });
            }
            "live" => self.go(Screen::InFlight),
            "history" => {
                self.stream_sel = 0;
                self.go(Screen::PostFlight);
            }
            "setup" | "details" => self.go(Screen::Results),
            "settings" => self.go(Screen::Settings),
            "help" => self.go(Screen::Help),
            _ => {}
        }
    }

    /// Record only, stream and record, or the quick check.
    fn choose_test(&mut self, id: &str) {
        self.quick_next = id == "quick";
        self.show_bw_help = id == "stream_record";
        self.st.last_test = if self.st.remember_test { id } else { "full" }.to_string();
        self.st.save();
        // The watcher was started for the old choice: restart it so the
        // test length matches.
        if let Some(h) = &self.test_handle
            && !matches!(h.phase(), Phase::Measuring)
        {
            h.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            self.test_handle = None;
            self.watch_retry_at = 0.0;
        }
    }

    fn close_recording_popup(&mut self, path: &str) {
        if self
            .recording_popup
            .as_ref()
            .is_some_and(|r| r.path == path)
        {
            self.recording_popup = None;
            self.show_recording_popup = false;
        }
    }

    fn set_platform(&mut self, name: &str, on: bool) {
        if self.st.platforms.is_empty() {
            self.st.platforms.push(self.st.platform.name().to_string());
        }
        self.st.platforms.retain(|p| p != name);
        if on {
            self.st.platforms.push(name.to_string());
        }
        if self.st.platforms.is_empty() {
            self.st.platforms.push(name.to_string());
        }
        if let Some(first) = self.st.platforms.first() {
            self.st.platform = match first.as_str() {
                "YouTube" => Platform::YouTube,
                "Kick" => Platform::Kick,
                _ => Platform::Twitch,
            };
        }
        if self.st.platforms.len() == 1 {
            self.st.platforms.clear();
        }
        self.st.save();
        self.recompute();
    }

    /// "key=json" from Settings: any plain setting, with side effects for the
    /// few that need them.
    fn set_setting(&mut self, arg: &str) {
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

    fn fix_act(&mut self, ctx: &Ctx, a: &str) {
        let cur = self.current_issue().cloned();
        let advance = |app: &mut Self| {
            app.detected = None;
            app.show_other_fixes = false;
            app.fix_idx += 1;
            while app.fix_idx < app.fix_queue.len() {
                let id = &app.fix_queue[app.fix_idx].id;
                if app.fixed.contains(id) || app.st.kept_issues.contains(id) {
                    app.fix_idx += 1;
                } else {
                    break;
                }
            }
        };
        match a {
            "report" => {
                if let Some(i) = &cur {
                    self.open_report(format!("{}: \"{}\"", i.area, i.title));
                }
            }
            "next" => self.do_act(ctx, NextAct::NextIssue),
            "confirm_ok" => self.confirm = None,
            "check" => self.check_changes(ctx),
            "optional_ok" => self.optional_ok = true,
            "fps_ask" => self.fps_ask_open = true,
            "back_skipped" => {
                if let Some(idx) = self
                    .fix_queue
                    .iter()
                    .position(|q| self.skipped.contains(&q.id) && !self.fixed.contains(&q.id))
                {
                    let id = self.fix_queue[idx].id.clone();
                    self.skipped.retain(|k| k != &id);
                    self.fix_idx = idx;
                    self.detected = None;
                }
            }
            "skip_optional" => {
                for i in &self.fix_queue[self.fix_idx.min(self.fix_queue.len())..] {
                    self.skipped.push(i.id.clone());
                }
                self.fix_idx = self.fix_queue.len();
                self.set_step(4);
            }
            "skip" => {
                if let Some(i) = &cur {
                    self.skipped.push(i.id.clone());
                }
                advance(self);
            }
            "keep" => {
                if let Some(i) = &cur {
                    if !self.st.kept_issues.contains(&i.id) {
                        self.st.kept_issues.push(i.id.clone());
                        self.st.save();
                    }
                    log::info!("User kept {} as it is", i.id);
                    self.recompute();
                }
                advance(self);
            }
            "manual" => {
                if let Some(i) = &cur {
                    self.fixed.push(i.id.clone());
                    log::info!("User marked {} as changed", i.id);
                    let picked =
                        self.picks.get(&i.id).cloned().or_else(|| {
                            i.options.iter().find(|o| o.suggested).map(|o| o.id.clone())
                        });
                    // Game changes: watch the settings file to confirm they saved.
                    if analysis::place_of(&i.id) == analysis::Place::Game {
                        let changes: Vec<analysis::Change> = i
                            .options
                            .iter()
                            .find(|o| Some(&o.id) == picked.as_ref())
                            .map(|o| o.changes.clone())
                            .unwrap_or_default();
                        let in_game: Vec<analysis::Change> = changes
                            .into_iter()
                            .filter(|c| {
                                !c.menu.starts_with("Steam ›")
                                    && !c.menu.starts_with("Heroic")
                                    && !c.menu.starts_with("Lutris")
                                    && !c.menu.starts_with("Bottles")
                                    && !c.menu.contains("NVIDIA app")
                                    && !c.menu.contains("AMD Software")
                                    && !c.menu.contains("Intel Graphics")
                            })
                            .collect();
                        if let Some(g) = self.target_game().map(|g| g.name.clone())
                            && !in_game.is_empty()
                        {
                            let since = self.game_file_saved(&g).unwrap_or(0);
                            self.confirm = Some(ConfirmWatch {
                                game: g,
                                changes: in_game,
                                since,
                                started: self.clock,
                                result: None,
                            });
                            self.poll_next = 0.0;
                        }
                    }
                    let what = i
                        .options
                        .iter()
                        .find(|o| Some(&o.id) == picked.as_ref())
                        .map(|o| lower_first(o.name.trim_end_matches('.')))
                        .unwrap_or_else(|| "a setting".into());
                    self.note_change(format!(
                        "You changed: {what} ({})",
                        analysis::impact_of(&i.id).to_lowercase()
                    ));
                }
                advance(self);
            }
            x if x.starts_with("fps:") => {
                let v: u32 = x[4..].parse().unwrap_or(0);
                if let Some(g) = self
                    .test
                    .as_ref()
                    .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()))
                {
                    if v > 0 {
                        self.st.game_fps_said.insert(g, v);
                    } else {
                        self.st.game_fps_said.remove(&g);
                    }
                    self.st.save();
                }
                self.fps_ask_open = false;
                self.recompute();
            }
            j if j.starts_with("jump:") => {
                if let Ok(n) = j[5..].parse::<usize>() {
                    self.fix_idx = n;
                    self.detected = None;
                }
            }
            j if j.starts_with("pick:") => {
                if let Some(i) = &cur {
                    self.picks.insert(i.id.clone(), j[5..].to_string());
                }
            }
            j if j.starts_with("unkeep:") => {
                let id = j[7..].to_string();
                self.st.kept_issues.retain(|k| k != &id);
                self.st.save();
                self.recompute();
                self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
                self.fix_idx = self.fix_queue.iter().position(|i| i.id == id).unwrap_or(0);
            }
            h if h.starts_with("hide:") => {
                if let Some(i) = &cur {
                    let oid = &h[5..];
                    let label = i
                        .options
                        .iter()
                        .find(|o| o.id == oid)
                        .map(|o| o.name.clone())
                        .unwrap_or_default();
                    self.st.hidden_options.push(HiddenOption {
                        key: format!("{}:{}", i.id, oid),
                        label,
                    });
                    self.st.save();
                    self.recompute();
                    if let Some(q) = self.fix_queue.get_mut(self.fix_idx) {
                        let st = &self.st;
                        let had = q.options.iter().any(|o| o.suggested);
                        q.options.retain(|o| !st.is_hidden(&q.id, &o.id));
                        if had
                            && !q.options.iter().any(|o| o.suggested)
                            && let Some(o) = q.options.first_mut()
                        {
                            o.suggested = true;
                        }
                    }
                }
            }
            "manual_or_next" => {
                if self.detected.is_some() {
                    self.do_act(ctx, NextAct::NextIssue);
                } else {
                    self.fix_act(ctx, "manual");
                }
            }
            _ => {}
        }
    }

    /// Ready to go live › "Go to Fixes": back to the first skipped one.
    fn review_skipped(&mut self) {
        if let Some(pos) = self
            .fix_queue
            .iter()
            .position(|i| self.skipped.contains(&i.id) && !analysis::is_optional(i))
        {
            self.fix_idx = pos;
            self.skipped.retain(|id| id != &self.fix_queue[pos].id);
            self.detected = None;
        } else if self.fix_idx >= self.fix_queue.len() {
            self.fix_queue.clear();
        }
        self.set_step(3);
        let first_open = self
            .fix_queue
            .iter()
            .position(|i| !self.fixed.contains(&i.id));
        if (self.fix_idx >= self.fix_queue.len()
            || self
                .fix_queue
                .get(self.fix_idx)
                .map(|i| self.fixed.contains(&i.id))
                .unwrap_or(false))
            && let Some(p) = first_open
        {
            self.fix_idx = p;
        }
    }

    fn report_stream(&mut self) {
        if self.streams.is_empty() {
            return;
        }
        let sel = self.stream_sel.min(self.streams.len() - 1);
        let l = &self.streams[sel];
        let p = self.stream_sums.get(sel).cloned().unwrap_or_default();
        let msg = format!(
            "Summary for the stream at {}: {}, internet dropped {:.2}%, encoder skipped {:.2}%, rendering skipped {:.2}%, avg {:.0} kbps, {} reconnects",
            history::fmt_time(l.started_at),
            p.grade,
            p.net_frac * 100.0,
            p.enc_frac * 100.0,
            p.render_frac * 100.0,
            p.avg_kbps,
            p.reconnects
        );
        self.open_report(msg);
    }

    fn save_report(&mut self) {
        let Some(mut rb) = self.report.take() else {
            return;
        };
        let sections = self.report_sections(&rb);
        match report::save(&sections, &rb.id) {
            Ok(p) => {
                rb.saved = Some(p);
                rb.error = None;
            }
            Err(e) => rb.error = Some(e),
        }
        self.report = Some(rb);
    }

    /// The text "Copy as text" puts on the clipboard (no names, keys or scenes).
    pub fn setup_text(&self) -> String {
        analysis::setup_text(&self.analysis)
    }
}

fn parse_style(s: &str) -> Option<Style> {
    match s {
        "Competitive" => Some(Style::Competitive),
        "Balanced" => Some(Style::Balanced),
        "Cinematic" => Some(Style::Cinematic),
        _ => None,
    }
}
