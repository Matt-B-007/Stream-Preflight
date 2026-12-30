// SPDX-License-Identifier: GPL-3.0-or-later
//! Background work: scans, polls and what they bring back.

use super::*;
use crate::update::Progress;
use serde_json::{Value, json};

/// Link and address of the README's install section.
const STEPS: [&str; 2] = [
    "Install steps",
    "https://github.com/Matt-B-007/Stream-Preflight#install-cachyos",
];

/// Reads OBS through the shared connection, or directly if it isn't running.
pub(super) fn obs_now(
    hub: Option<&std::sync::mpsc::Sender<crate::streamwatch::Cmd>>,
    host: &str,
    port: u16,
    pw: Option<&str>,
) -> (Option<ObsSnapshot>, Option<String>) {
    match hub {
        Some(h) => crate::streamwatch::request_snapshot(h),
        None => read_obs(host, port, pw),
    }
}

pub(super) fn read_obs(
    host: &str,
    port: u16,
    pw: Option<&str>,
) -> (Option<ObsSnapshot>, Option<String>) {
    match crate::obs::Client::connect(host, port, pw) {
        Ok(mut c) => (Some(crate::obs::snapshot_live(&mut c)), None),
        Err(e) => {
            log::info!("OBS not connected: {e}");
            (crate::obs::snapshot_saved(), Some(e.to_string()))
        }
    }
}

/// Running programs that could be games, plus each settings file's change time.
/// The same text means nothing worth re-reading changed.
/// Work for the poll thread, which keeps one process list between polls.
pub(super) type SysJob = Box<dyn FnOnce(&mut Option<sysinfo::System>) + Send>;

/// Starts the poll thread. It runs each job it's sent, in order, and stops
/// when Preflight drops the sender.
pub(super) fn sys_worker() -> Option<std::sync::mpsc::Sender<SysJob>> {
    let (tx, rx) = channel::<SysJob>();
    std::thread::Builder::new()
        .name("poll".into())
        .spawn(move || {
            let mut sys = crate::hardware::new_system();
            for job in rx {
                job(&mut sys);
            }
        })
        .ok()?;
    Some(tx)
}

pub(super) fn poll_signature(
    procs: &[(String, f32)],
    running: &[crate::hardware::GameProc],
    files: &[std::path::PathBuf],
) -> String {
    let known: Vec<String> = crate::games::profiles()
        .into_iter()
        .flat_map(|p| p.processes)
        .collect();
    let mut names: Vec<&str> = procs
        .iter()
        .map(|(n, _)| n.as_str())
        .filter(|n| known.iter().any(|k| crate::games::process_matches(n, k)))
        .collect();
    names.extend(running.iter().map(|g| g.exe.as_str()));
    names.sort_unstable();
    names.dedup();
    let mut sig = names.join(",");
    for f in files {
        let t = std::fs::metadata(f)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        sig.push_str(&format!("|{t}"));
    }
    sig
}

impl App {
    pub(super) fn start_scan(&mut self, ctx: Ctx, with_network: bool) {
        if self.scan.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let net_progress = Arc::new(Mutex::new(0.0));
        let cancel = Arc::new(AtomicBool::new(false));
        let (np, cn) = (net_progress.clone(), cancel.clone());
        let host = self.st.obs_host.clone();
        let port = self.st.obs_port;
        let pw = self.pw();
        let need_hw = self.hw.is_none();
        let hints = self.game_hints();
        let hub = self.watch.as_ref().map(|w| w.cmd.clone());
        // Reuse a good upload result from the last 6 hours (kept across restarts)
        // instead of testing again on every scan.
        if self.net.is_none() {
            self.net = crate::network::load_recent();
        }
        let fresh = self
            .net
            .as_ref()
            .map(|n| n.reusable(crate::util::unix_now()))
            .unwrap_or(false);
        let do_net = with_network && self.st.network_test_on_scan && !fresh;
        let c2 = ctx.clone();
        std::thread::Builder::new()
            .name("scan".into())
            .spawn(move || {
                let send = |m: ScanMsg| {
                    let _ = tx.send(m);
                    c2.request_repaint();
                };
                if need_hw {
                    send(ScanMsg::Step("Checking your hardware…".into()));
                    send(ScanMsg::Hardware(crate::hardware::scan()));
                }
                send(ScanMsg::Monitors(crate::monitors::detect()));
                send(ScanMsg::Step("Reading your game settings…".into()));
                let mut sys = crate::hardware::new_system();
                let procs = crate::hardware::running_process_names(&mut sys);
                send(ScanMsg::Procs(crate::hardware::other_recorders(&procs)));
                let running = crate::hardware::game_processes(&mut sys);
                send(ScanMsg::Games(crate::games::scan(
                    &procs, &running, &hints, &mut sys,
                )));
                send(ScanMsg::Step("Connecting to OBS…".into()));
                let (snap, err) = obs_now(hub.as_ref(), &host, port, pw.as_deref());
                send(ScanMsg::Obs(snap.map(Box::new), err));
                if do_net {
                    send(ScanMsg::Step(
                        "Testing your upload speed (up to 15 seconds)…".into(),
                    ));
                    send(ScanMsg::Net(crate::network::run(np, cn)));
                }
                send(ScanMsg::Done);
            })
            .expect("spawn scan");
        self.scan = Some(ScanJob {
            rx,
            step: "Starting…".into(),
            net_progress,
            _cancel: cancel,
        });
        log::info!("Scan started (network test: {do_net})");
    }

    /// (Re)starts the stream watcher with the current OBS details.
    pub(super) fn start_watch(&mut self, ctx: &Ctx) {
        let profiles = crate::games::profiles();
        let cfg = crate::streamwatch::WatchConfig {
            host: self.st.obs_host.clone(),
            port: self.st.obs_port,
            password: self.pw(),
            game_processes: profiles
                .iter()
                .map(|p| (p.name.clone(), p.processes.clone()))
                .collect(),
        };
        self.watch = Some(crate::streamwatch::start(cfg, ctx.waker()));
    }

    pub(super) fn start_poll(&mut self, ctx: &Ctx) {
        if self.poll.is_some() || self.scan.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let (h, p, pw) = (self.st.obs_host.clone(), self.st.obs_port, self.pw());
        let hub = self.watch.as_ref().map(|w| w.cmd.clone());
        let hints = self.game_hints();
        let c = ctx.clone();
        // Re-reading every game's settings files is the heavy part: only do it when a
        // game started or stopped, a settings file changed, or a minute has passed.
        let files: Vec<std::path::PathBuf> = self
            .games
            .iter()
            .flat_map(|g| g.files.iter().filter_map(|f| f.real_path.clone()))
            .collect();
        let prev_sig = self.poll_sig.clone();
        let now = ctx.time();
        let force = self.games.is_empty() || now >= self.poll_full_at;
        if force {
            self.poll_full_at = now + 60.0;
        }
        let job: SysJob = Box::new(move |sys| {
            // One refresh: running games (with their command lines), then the
            // names from that same list. CPU use isn't needed here.
            let running = crate::hardware::game_processes(sys);
            let procs = sys
                .as_ref()
                .map(crate::hardware::listed_names)
                .unwrap_or_default();
            let sig = poll_signature(&procs, &running, &files);
            let games = if force || sig != prev_sig {
                Some(crate::games::scan(&procs, &running, &hints, sys))
            } else {
                None
            };
            let (o, e) = obs_now(hub.as_ref(), &h, p, pw.as_deref());
            let _ = tx.send((games, sig, o, e));
            c.request_repaint();
        });
        // The worker keeps its process list between polls, so only new
        // programs have their details read.
        let job = match &self.poll_worker {
            Some(w) => w.send(job).err().map(|e| e.0),
            None => Some(job),
        };
        if let Some(job) = job {
            match sys_worker() {
                Some(w) => {
                    let _ = w.send(job);
                    self.poll_worker = Some(w);
                }
                None => return,
            }
        }
        self.poll = Some(PollJob { rx });
    }

    pub(super) fn poll_jobs(&mut self, ctx: &Ctx) {
        let mut done = false;
        let mut changed = false;
        // The bar is full: tell the player, who's in the game, to stop recording.
        if !self.measure_pinged
            && !self.auto_test
            && self.st.notify_test_done
            && let Some(h) = &self.test_handle
            && h.phase() == Phase::Measuring
            && h.state
                .lock()
                .map(|s| s.elapsed >= s.target)
                .unwrap_or(false)
        {
            self.measure_pinged = true;
            self.notify_away(
                ctx,
                "Test done · stop recording",
                "Stop recording in OBS and Preflight shows your results.",
            );
        }
        if self.test_handle.is_none() {
            self.measure_pinged = false;
        }
        if let Some(job) = self.scan.as_mut() {
            while let Ok(m) = job.rx.try_recv() {
                match m {
                    ScanMsg::Step(s) => job.step = s,
                    ScanMsg::Hardware(h) => self.hw = Some(h),
                    ScanMsg::Monitors(m) => {
                        if self.st.monitor_auto
                            && let Some(pick) = m
                                .iter()
                                .find(|x| x.name == self.st.monitor_name)
                                .or_else(|| m.first())
                        {
                            self.st.monitor_name = pick.name.clone();
                            self.st.monitor_hz = pick.max_hz.max(pick.current_hz).max(30);
                        }
                        self.monitors = m;
                    }
                    ScanMsg::Games(g) => {
                        self.history.note_settings(&g);
                        self.games = g;
                    }
                    ScanMsg::Procs(p) => self.other_recorders = p,
                    ScanMsg::Obs(s, e) => {
                        self.obs = s.map(|b| *b);
                        self.obs_error = e;
                    }
                    ScanMsg::Net(n) => {
                        crate::network::save(&n);
                        self.net = Some(n);
                    }
                    ScanMsg::Done => done = true,
                }
                changed = true;
            }
        }
        if changed {
            self.recompute();
        }
        if done {
            self.scan = None;
            self.last_scan = Some(crate::util::unix_now());
            let a = &self.analysis;
            self.history.add(history::Entry {
                time: crate::util::unix_now(),
                kind: "scan".into(),
                score: a.score,
                upload_avg: self.net.as_ref().filter(|n| n.ok).map(|n| n.avg_mbps),
                upload_low: self.net.as_ref().filter(|n| n.ok).map(|n| n.low_mbps),
                gpu_avg: None,
                cpu_avg: None,
                game: None,
                skipped_pct: None,
                maxed_pct: None,
                smooth: None,
                setup: Some(a.setup_score),
            });
            if !self.first_scan_done {
                self.first_scan_done = true;
                // Returning user with nothing changed: go straight to the final checks.
                if let Some(lp) = &self.st.last_preflight {
                    let recent = crate::util::unix_now() - lp.time < 7 * 24 * 3600;
                    if recent
                        && lp.signature == self.signature()
                        && self.screen == Screen::TestAndFixes
                    {
                        self.returning = true;
                        self.step = STEP_DONE;
                        log::info!("Returning user: nothing changed since the last pre-flight");
                    }
                }
            }
            self.st.save();
        }

        if let Some(p) = &self.poll
            && let Ok((g, sig, o, e)) = p.rx.try_recv()
        {
            self.poll = None;
            self.poll_sig = sig;
            if let Some(g) = g {
                self.games = g;
            }
            if o.is_some() || self.obs.is_none() {
                self.obs = o;
            }
            self.obs_error = e;
            self.recompute();
            self.check_fix_detected();
            self.check_confirm(ctx);
        }
        if let Some(rx) = &self.conn_rx
            && let Ok((s, e)) = rx.try_recv()
        {
            self.obs = s;
            self.obs_error = e;
            self.conn_rx = None;
            // Keep the password only once it has worked, so a mistyped
            // attempt never replaces a good one.
            if self.obs.as_ref().is_some_and(|o| o.connected)
                && self.st.obs_remember_password
                && !self.password.is_empty()
            {
                crate::config::save_secret(&self.password);
            }
            self.recompute();
        }
        // Once a day (and at start while an update waits), if allowed: read GitHub's public release list. Nothing about you is sent.
        let now_unix = crate::util::unix_now();
        if self.st.updates_auto
            && self.update_rx.is_none()
            && self.update_result.is_none()
            && (now_unix - self.st.last_update_check > 24 * 3600
                || crate::update::is_newer(&self.st.update_known))
        {
            self.st.last_update_check = now_unix;
            self.st.save();
            let (tx, rx) = channel();
            let beta = self.st.updates_beta;
            std::thread::spawn(move || {
                let _ = tx.send(crate::update::check(beta));
            });
            self.update_rx = Some(rx);
        }
        if !self.update_notified
            && let Some(Ok(u)) = &self.update_result
            && u.newer
        {
            self.update_notified = true;
            let (t, b) = (
                format!("Stream Preflight v{} is available", u.latest),
                "Install it in Settings › About.".to_string(),
            );
            self.notify_away(ctx, &t, &b);
        }
        if let Some(rx) = &self.install_rx {
            let mut over = false;
            while let Ok(p) = rx.try_recv() {
                over = matches!(p, Progress::Done | Progress::Failed(_));
                if let Some(i) = &mut self.install {
                    i.1 = p;
                }
            }
            if over {
                self.install_rx = None;
            }
        }
        if let Some(rx) = &self.update_rx
            && let Ok(r) = rx.try_recv()
        {
            if let Ok(u) = &r {
                self.st.update_known = if u.newer {
                    u.latest.clone()
                } else {
                    String::new()
                };
                self.st.last_update_check = crate::util::unix_now();
                self.st.save();
            }
            self.update_result = Some(r);
            self.update_rx = None;
        }

        if let Some(rx) = &self.preview_rx
            && let Ok(p) = rx.try_recv()
        {
            self.preview_rx = None;
            self.preview = Some(p);
            self.auto_clean_recording(ctx);
        }
        if let Some(w) = &self.watch {
            let (live, done) = match w.state.lock() {
                Ok(mut g) => (g.live.clone(), g.finished.take()),
                Err(_) => (None, None),
            };
            let started = self.live.is_none() && live.is_some();
            self.live = live;
            self.live_alert(ctx);
            if started {
                // A stream started for a stream + record test is a test, not a real stream.
                let testing = self
                    .test_handle
                    .as_ref()
                    .map(|h| h.phase() == Phase::Measuring && !self.auto_test)
                    .unwrap_or(false)
                    || (self.test_handle.is_some() && self.show_bw_help);
                if !testing && self.st.inflight_auto && self.screen != Screen::GetStarted {
                    // Inside Preflight's own window only; it never pops over the game.
                    self.go(Screen::Live);
                }
                if self.st.bandwidth_test_pending && !testing {
                    // The test flag is still on, but no test is running: this may be a real stream nobody can see.
                    self.flag_question = true;
                    self.flag_real = false;
                    log::info!(
                        "Stream started with the bandwidth-test flag still marked on and no test running: asking"
                    );
                    self.notify_away(ctx, "Is this a real stream?", "The bandwidth-test flag may still be in your stream key. If it is, viewers can't see you. Open Preflight to check.");
                }
            }
            if let Some(mut l) = done {
                if self.st.bandwidth_test_pending {
                    l.bandwidth_test = true;
                    crate::streamwatch::resave(&l);
                }
                if self.flag_real {
                    // The user said this was a real stream: never label it a test.
                    l.bandwidth_test = false;
                    crate::streamwatch::resave(&l);
                }
                self.flag_question = false;
                self.flag_real = false;
                let p = crate::streamwatch::summarize(&l);
                if let Some(k) = l.rec_kbps.filter(|_| l.rec_seconds >= 120.0) {
                    self.st.rec_kbps_seen = Some(k);
                    self.st.save();
                    self.recompute();
                }
                self.toast(ctx, format!("Stream ended · {}", p.grade));
                self.notify_away(
                    ctx,
                    if l.bandwidth_test {
                        "Test stream ended"
                    } else {
                        "Stream ended"
                    },
                    &format!(
                        "{} · {}. Your stream summary is ready.",
                        crate::streamwatch::fmt_duration(p.duration),
                        p.grade
                    ),
                );
                if self.st.notify_test_done {
                    ctx.send(WinCmd::Attention);
                }
                self.set_streams(crate::streamwatch::past_streams());
                self.stream_sel = 0;
                self.stream_notice = Some((
                    format!(
                        "Your {} ended · {} · {}",
                        if l.bandwidth_test {
                            "test stream"
                        } else {
                            "stream"
                        },
                        crate::streamwatch::fmt_duration(p.duration),
                        p.grade
                    ),
                    grade_color(p.grade_level),
                ));
            }
        }

        // Test finished or failed?
        let finished = self.test_handle.as_ref().and_then(|h| {
            let s = h.state.lock().ok()?;
            match &s.phase {
                Phase::Finished => s.result.clone().map(Ok),
                Phase::Failed(e) => Some(Err(e.clone())),
                _ => None,
            }
        });
        if let Some(f) = finished {
            self.test_handle = None;
            if f.is_err() {
                self.auto_test = false;
                self.auto_drop = false;
            }
            match f {
                Ok(r) if self.auto_test => {
                    if let Some(r) = self.auto_result(ctx, r) {
                        self.on_test_done(ctx, r);
                    }
                }
                Ok(r) => self.on_test_done(ctx, r),
                Err(e) if e == livetest::CANCELLED => {}
                Err(e) => {
                    let now = ctx.time();
                    if e.contains("Couldn't reach OBS")
                        || e.contains("password")
                        || e.contains("rejected")
                    {
                        // Keep watching quietly; OBS may just not be open yet.
                        self.watch_retry_at = now + 5.0;
                    } else {
                        self.fail_banner = Some(format!("The test stopped early: {e}"));
                        self.watch_retry_at = now + 5.0;
                    }
                }
            }
        }
    }

    /// When the game's settings file was last saved (from the latest scan).
    pub(super) fn game_file_saved(&self, game: &str) -> Option<i64> {
        self.games
            .iter()
            .find(|g| g.name == game)
            .and_then(|g| g.files.iter().filter_map(|f| f.modified).max())
    }
}

impl App {
    /// Settings › About › Install.
    pub(super) fn install_update(&mut self, ctx: &Ctx) {
        self.go(Screen::Settings);
        self.settings_tab = settings::TAB_UPDATES;
        let Some(Ok(u)) = &self.update_result else {
            return;
        };
        if !u.newer || self.install_rx.is_some() || self.install_done() {
            return;
        }
        let u = u.clone();
        // Installing takes CPU, disk and network, and a restart ends a test.
        if self.live.is_some() || self.test_handle.is_some() {
            self.install = Some((
                u.latest,
                Progress::Failed(
                    "Not while you're live or testing. Try again when you're done.".into(),
                ),
            ));
            return;
        }
        log::info!("User chose to install {}", u.latest);
        self.install = Some((u.latest.clone(), Progress::Downloading));
        let (tx, rx) = channel();
        let c = ctx.clone();
        std::thread::spawn(move || {
            crate::update::install(&u, &|p| {
                let _ = tx.send(p);
                c.request_repaint();
            });
        });
        self.install_rx = Some(rx);
    }

    pub(super) fn install_done(&self) -> bool {
        matches!(self.install, Some((_, Progress::Done)))
    }

    /// Closes this window and opens the new version.
    pub(super) fn restart_updated(&mut self, ctx: &Ctx) {
        if !self.install_done() || self.live.is_some() || self.test_handle.is_some() {
            return;
        }
        self.st.save();
        if crate::traymode::restart_window() {
            log::info!("Restarting into the new version");
            self.quitting = true;
            ctx.send(WinCmd::Close);
        }
    }

    /// Settings › About: what's known about a new version, and the one button.
    pub(super) fn snap_update(&self) -> Value {
        if let Some((v, p)) = &self.install {
            let busy = |t: String| json!({"text": t, "busy": true});
            return match p {
                Progress::Downloading => busy(format!("Downloading version {v}…")),
                Progress::Checking => busy("Checking its signature and trying it…".into()),
                Progress::Installing => {
                    busy("Installing. Your desktop asks for your password.".into())
                }
                Progress::Done => {
                    let wait = self.live.is_some() || self.test_handle.is_some();
                    json!({
                        "done": true,
                        "text": if wait {
                            format!("Version {v} is installed. Restart Preflight when you're done streaming or testing.")
                        } else {
                            format!("Version {v} is installed. Restart Preflight to use it.")
                        },
                        "button": if wait { Value::Null } else { json!(["Restart Preflight", "update_restart"]) },
                    })
                }
                Progress::Failed(why) => json!({
                    "text": why, "bad": true, "page": STEPS,
                    "button": ["Try again", "update_install"],
                }),
            };
        }
        match &self.update_result {
            Some(Ok(u)) if u.newer => match crate::update::can_install() {
                Ok(()) => json!({
                    "text": format!("Version {} is out. Preflight checks its signature, then pacman installs it with your password.", u.latest),
                    "button": [format!("Install {}", u.latest), "update_install"], "page": ["Release page", u.url],
                }),
                Err(why) => {
                    json!({"text": format!("Version {} is out. {why}", u.latest), "page": STEPS})
                }
            },
            Some(Ok(_)) => json!({"text": "You have the newest version."}),
            Some(Err(e)) => json!({"text": format!("Couldn't check: {e}")}),
            None if self.update_rx.is_some() => json!({"text": "Checking…"}),
            None => json!({"text": ""}),
        }
    }
}
