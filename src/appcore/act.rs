// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window's buttons do: every click arrives here as a name and an
//! argument, from the QML.

use super::*;

impl App {
    /// One action from the window.
    pub fn act(&mut self, ctx: &Ctx, name: &str, arg: &str) {
        let on = arg == "true" || arg == "on" || arg == "1";
        self.note_step(name, arg);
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
            "fixes" => self.do_act(ctx, NextAct::Step(STEP_FIXES)),
            "setup" => self.go(Screen::Details),
            "arm_test" => self.do_act(ctx, NextAct::ArmTest),
            "quick_test" => {
                self.quick_next = true;
                self.do_act(ctx, NextAct::ArmTest);
            }
            "ready" => self.do_act(ctx, NextAct::Step(STEP_DONE)),
            "connect_obs" => self.go(Screen::GetStarted),
            // Get started's one button: how you stream is chosen, now the test.
            "style_done" => {
                self.st.hints_seen.push("picked_style".into());
                self.st.save();
                self.do_act(ctx, NextAct::Step(STEP_TEST));
            }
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
                self.st.save();
                self.screen = Screen::Deck;
                self.start_poll(ctx);
            }
            "get_started_back" => self.screen = Screen::Deck,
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
            "see_preview" => self.go(Screen::Details),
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
                self.go(Screen::History);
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
            "fix" => self.fix_step(ctx, arg),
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
                self.go(Screen::TestAndFixes);
                self.step = STEP_FIXES;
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
                    if self.screen != Screen::TestAndFixes {
                        self.go(Screen::TestAndFixes);
                    }
                    self.set_step(STEP_TEST);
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
                self.step = STEP_TEST;
                self.start_scan(ctx.clone(), true);
            }
            "update_install" => self.install_update(ctx),
            "update_restart" => self.restart_updated(ctx),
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
                    let url = super::report_box::issue_url(&r.summary);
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
            "deck" => self.go(Screen::Deck),
            "test" | "fixes" => {
                self.tree_pf_open = true;
                if self.screen != Screen::TestAndFixes {
                    self.go(Screen::TestAndFixes);
                }
                self.returning = false;
                self.set_step(if to == "test" { 2 } else { 3 });
            }
            "live" => self.go(Screen::Live),
            "history" => {
                self.stream_sel = 0;
                self.go(Screen::History);
            }
            "setup" | "details" => self.go(Screen::Details),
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
        self.set_step(STEP_FIXES);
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
