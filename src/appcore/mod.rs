// SPDX-License-Identifier: GPL-3.0-or-later
//! The app window: menu, first-run setup, the guided pre-flight, results,
//! history, settings, help, and the one-box problem report.

use crate::analysis::{self, Analysis, Issue, Status};
use crate::config::{HiddenOption, LastPreflight, Platform, Settings, Style};
use crate::games::GameResult;
use crate::hardware::HardwareInfo;
use crate::history::{self, History};
use crate::livetest::{self, Phase, TestHandle, TestResult};
use crate::monitors::Monitor;
use crate::network::NetResult;
use crate::obs::ObsSnapshot;
use crate::report::{self, SelfTest};
use crate::waker::Waker;
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

mod act;
mod connect;
mod fixes;
mod flow;
mod help;
mod history_page;
mod home;
mod live;
mod pcs;
mod preflight;
mod results;
mod settings;
mod setup;
mod shell;
mod snap;
mod snap2;
mod state;
mod test;
mod tray;
mod undo;
mod widgets;

use self::home::*;
use self::state::*;
use self::widgets::*;

/// What the pinned Next button (and one-click error buttons) do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NextAct {
    Step(u8),
    Screen(Screen),
    NextIssue,
    CheckChanges,
    /// Open Settings at the OBS connection.
    ObsSettings,
    /// Open Help at "OBS won't connect".
    ObsHelp,
    /// A button of the current fix ("manual" = I changed it, "skip_optional").
    FixAction(&'static str),
    /// Hide the window to the system tray.
    ToTray,
    /// Start watching OBS for the test (it begins when OBS records).
    ArmTest,
    /// The Connect OBS page (password and how to turn on the WebSocket server).
    ConnectObs,
}

/// Before/after numbers from "Check my changes".
#[derive(Clone, Debug)]
struct Compare {
    before_score: u8,
    after_score: u8,
    before: TestResult,
    after: TestResult,
}

/// How many past streams History lets you open (the newest ones).
const OPEN_STREAMS: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SetupPage {
    ConnectObs,
    HowYouStream,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    /// The overview: Get started, then one plain answer and the latest results.
    Home,
    Setup,
    Preflight,
    Results,
    PostFlight,
    /// While you're live.
    InFlight,
    Settings,
    Help,
}

enum ScanMsg {
    Step(String),
    Hardware(HardwareInfo),
    Monitors(Vec<Monitor>),
    Games(Vec<GameResult>),
    Procs(Vec<String>),
    // Boxed: a snapshot is large, and the other messages are small.
    Obs(Option<Box<ObsSnapshot>>, Option<String>),
    Net(NetResult),
    Done,
}

struct ScanJob {
    rx: Receiver<ScanMsg>,
    step: String,
    net_progress: Arc<Mutex<f32>>,
    _cancel: Arc<AtomicBool>,
}

/// Light refresh while the user works through steps 2–4: game settings,
/// running games and OBS, so Preflight can notice changes on its own.
struct PollJob {
    /// Games (None when nothing changed since the last poll), what was compared, OBS.
    rx: Receiver<PollResult>,
}

type PollResult = (
    Option<Vec<GameResult>>,
    String,
    Option<ObsSnapshot>,
    Option<String>,
);

struct ReportBox {
    context: String,
    /// "Short summary".
    summary: String,
    /// "What happened, and what did you expect?"
    note: String,
    /// Report ID, chosen when the dialog opens.
    id: String,
    /// The full text that will be saved or copied (the preview).
    text: String,
    /// The summary or note changed: rebuild the preview.
    dirty: bool,
    saved: Option<std::path::PathBuf>,
    error: Option<String>,
    copied: bool,
    /// "This creates a PUBLIC issue" is showing.
    github_confirm: bool,
}

/// After "I changed it" on a game fix: watch the game's settings file and
/// say whether the change really saved.
#[derive(Clone, Debug)]
struct ConfirmWatch {
    game: String,
    changes: Vec<analysis::Change>,
    /// When the game last saved before the click.
    since: i64,
    started: f64,
    /// (all saved, message)
    result: Option<(bool, String)>,
}

pub struct App {
    /// What's typed in the command search (Ctrl+K).
    command_query: String,
    fleet: crate::fleet::Fleet,
    /// Every video encoder on the PC and who's using it (refreshed while
    /// Your setup or a test is on screen).
    encoders: Vec<crate::encoders::EncoderInfo>,
    enc_watch: Option<crate::encoders::Watcher>,
    enc_next: f64,
    encodes_seen: Vec<crate::encoders::EncSession>,
    /// Platforms whose private test mode the user has set up this session.
    private_ok: std::collections::BTreeSet<String>,
    confirm: Option<ConfirmWatch>,
    st: Settings,
    password: String,
    screen: Screen,
    /// Which Get started page the Setup screen shows.
    setup_page: SetupPage,
    /// When to check a just-typed password (a moment after the last key).
    connect_at: Option<f64>,
    /// "Test done · stop recording" has been sent for this test.
    measure_pinged: bool,
    /// Live alerts: the worst level already told about, and when.
    live_alert_level: u8,
    live_alert_at: f64,
    /// Whether a program called "obs" is running, and when that was looked up.
    obs_proc: Option<(f64, bool)>,
    /// Settings › Privacy folder sizes, and when they were read.
    storage_sizes: Option<(f64, Vec<(usize, u64)>)>,
    /// Games with saved results, refreshed by recompute.
    saved_list: Vec<String>,
    /// Each saved game's test and its file time, so recompute only re-reads changed files.
    game_tests: std::collections::HashMap<String, (std::time::SystemTime, TestResult)>,
    home_games_open: bool,
    step: u8,
    hw: Option<HardwareInfo>,
    monitors: Vec<Monitor>,
    games: Vec<GameResult>,
    obs: Option<ObsSnapshot>,
    obs_error: Option<String>,
    other_recorders: Vec<String>,
    net: Option<NetResult>,
    test: Option<TestResult>,
    test_handle: Option<TestHandle>,
    watch_retry_at: f64,
    want_new_test: bool,
    /// Shared, so a page can hold it while drawing without copying it every frame.
    analysis: std::rc::Rc<Analysis>,
    scan: Option<ScanJob>,
    first_scan_done: bool,
    last_scan: Option<i64>,
    poll: Option<PollJob>,
    /// The thread polls run on (started with the first poll).
    poll_worker: Option<std::sync::mpsc::Sender<state::SysJob>>,
    poll_next: f64,
    // Fix step
    fix_queue: Vec<Issue>,
    fix_idx: usize,
    fixed: Vec<String>,
    skipped: Vec<String>,
    detected: Option<String>,
    /// When the current fix was seen in OBS (Fixes moves on a moment later).
    detected_at: f64,
    /// Every change behind a "Spotted it" that names only the first one.
    detected_more: Vec<String>,
    picks: std::collections::HashMap<String, String>,
    /// The user chose to go through the optional issues.
    optional_ok: bool,
    show_bw_help: bool,
    /// The test before "Check my changes", and the comparison once done.
    prev_test: Option<(TestResult, u8)>,
    compare: Option<Compare>,
    tree_pf_open: bool,
    show_all_fixes: bool,

    settings_tab: u8,
    pairing: Option<crate::pairing::Pairing>,
    /// "host" (streaming PC) or "client" (gaming PC) for the running pairing.
    pairing_kind: &'static str,
    pair_code_input: String,
    /// Streaming PC: showing a code for the gaming PC to type.
    pair_offer: bool,
    /// Gaming PC: the user clicked Pair.
    pair_try: bool,
    pair_status: String,
    side_measure: Option<crate::pairing::SideMeasure>,
    side_monitor: Option<crate::hardware::Monitor>,
    side_at: f64,
    /// Streaming PC: the gaming PC's numbers from the last test.
    side_test: Option<crate::pairing::SideTest>,
    test_counter: u64,
    reading_hist: std::collections::VecDeque<ReadingPoint>,
    reading_at: f64,
    tray: Option<crate::tray::Tray>,
    tray_tried: bool,
    win_hwnd: isize,
    hidden: bool,
    quitting: bool,
    /// Can the window be hidden (Windows, X11), or only minimized (Wayland)?
    can_hide: bool,
    /// Started with --tray (Windows; Linux uses the tray-only mode instead).
    start_hidden: bool,
    tray_hint_shown: bool,
    /// A stream started with the test flag still marked on: asking if it's real.
    flag_question: bool,
    /// The user said the running stream is real (flag removed).
    flag_real: bool,
    queued_fix_action: Option<String>,
    go_ready: bool,
    help_open: Option<usize>,
    pending_act: Option<NextAct>,
    /// The "Uninstall Stream Preflight?" dialog.
    /// The next test is a 1-minute quick re-test (Check my changes).
    quick_next: bool,
    /// Game whose "keep as is" choices are loaded in st.kept_issues.
    kept_game: Option<String>,
    /// The user chose to keep showing the old game's results while this game runs.
    switch_dismissed: Option<String>,
    /// Selected answer for "About what FPS do you get?" while editing.
    fps_ask_open: bool,
    show_other_fixes: bool,
    baseline_findings: BTreeSet<String>,
    baseline_mic_db: Option<f32>,
    baseline_obs: Option<ObsSnapshot>,
    // Final checks
    tick_dnd: bool,
    tick_title: bool,
    preflight_done: bool,
    returning: bool,
    // Other
    history: History,
    selftests: Vec<SelfTest>,
    report: Option<ReportBox>,
    fail_banner: Option<String>,
    update_rx: Option<Receiver<Result<crate::update::UpdateInfo, String>>>,
    update_result: Option<Result<crate::update::UpdateInfo, String>>,
    /// Help menu windows.
    whats_new_open: bool,
    shortcuts_open: bool,
    /// The tour's current step.
    tour: Option<usize>,
    update_notified: bool,
    conn_rx: Option<Receiver<(Option<ObsSnapshot>, Option<String>)>>,
    toast: Option<undo::Toast>,
    /// "Stream Preflight closed unexpectedly last time".
    crash_notice: Option<crate::logger::Unclean>,
    show_recording_popup: bool,
    /// The recording the reminder is about, while it's open.
    recording_popup: Option<crate::config::PendingRecording>,
    confirm_clear: bool,
    // Viewer preview
    preview: Option<crate::preview::Preview>,
    preview_rx: Option<Receiver<crate::preview::Preview>>,
    // Post-flight
    watch: Option<crate::streamwatch::WatchHandle>,
    live: Option<crate::streamwatch::LiveStatus>,
    /// What the last poll compared (running games, settings file times), and when
    /// the next full re-read of the game files is due.
    poll_sig: String,
    poll_full_at: f64,
    /// Preflight's own use (share of all CPU, MB), measured only while Help is open.
    own_usage: Option<(f32, f32)>,
    own_sys: Option<sysinfo::System>,
    own_next: f64,
    /// "Your stream ended" banner: its text and colour, until it's dismissed.
    stream_notice: Option<(String, Tone)>,
    streams: Vec<crate::streamwatch::StreamLog>,
    /// Each past stream's summary, same order as `streams`.
    stream_sums: Vec<crate::streamwatch::PostFlight>,
    stream_sel: usize,
    /// "Also running" before a test: the latest reading and when the next is due.
    also_now: Vec<crate::alsorunning::Seen>,
    also_next: f64,
    also_rx: Option<std::sync::mpsc::Receiver<AlsoReading>>,
    /// The PC's network byte counters at the last reading, and when.
    also_net: Option<(u64, u64, f64)>,
    /// Seconds since the window opened, as of the last tick.
    clock: f64,
}

/// One "Also running" reading from the poll thread: process names with CPU,
/// programs playing sound, and the network byte counters.
type AlsoReading = (Vec<(String, f32)>, Vec<String>, Option<(u64, u64)>);

// ---------------------------------------------------------------------------

/// What the logic needs from the window: the time, a way to wake it, and
/// whether it's minimized.
/// What the window should do, queued by the logic and done by the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinCmd {
    Show,
    Hide,
    Minimize,
    /// Bring it to the front (Wayland may only flash it).
    Raise,
    Attention,
    /// Quit.
    Close,
}

#[derive(Clone)]
pub struct Ctx {
    waker: Waker,
    start: std::time::Instant,
    minimized: Arc<AtomicBool>,
    focused: Arc<AtomicBool>,
    close_requested: Arc<AtomicBool>,
    cmds: Arc<Mutex<Vec<WinCmd>>>,
}

impl Ctx {
    pub fn new(waker: Waker) -> Self {
        Self {
            waker,
            start: std::time::Instant::now(),
            minimized: Arc::new(AtomicBool::new(false)),
            focused: Arc::new(AtomicBool::new(true)),
            close_requested: Arc::new(AtomicBool::new(false)),
            cmds: Arc::new(Mutex::new(Vec::new())),
        }
    }
    pub fn send(&self, c: WinCmd) {
        if let Ok(mut g) = self.cmds.lock() {
            g.push(c);
        }
        self.request_repaint();
    }
    /// The window's to-do list, emptied.
    pub fn take_cmds(&self) -> Vec<WinCmd> {
        self.cmds
            .lock()
            .map(|mut g| std::mem::take(&mut *g))
            .unwrap_or_default()
    }
    pub fn request_close(&self) {
        self.close_requested
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn take_close_requested(&self) -> bool {
        self.close_requested
            .swap(false, std::sync::atomic::Ordering::Relaxed)
    }
    pub fn set_focused(&self, f: bool) {
        self.focused.store(f, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn focused(&self) -> bool {
        self.focused.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// Seconds since the window opened.
    pub fn time(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    pub fn request_repaint(&self) {
        self.waker.request_repaint();
    }
    /// The window reads the state on its own timer, so a later wake-up
    /// needs nothing extra.
    pub fn repaint_in(&self, _ms: u64) {}
    pub fn waker(&self) -> Waker {
        self.waker.clone()
    }
    pub fn set_minimized(&self, m: bool) {
        self.minimized
            .store(m, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn minimized(&self) -> bool {
        self.minimized.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl App {
    pub fn logic(&mut self, ctx: &Ctx) {
        self.clock = ctx.time();
        self.poll_jobs(ctx);
        let t = ctx.time();
        self.connect_tick(ctx, t);
        self.tray_logic(ctx);
        let t_now = ctx.time();
        self.track_readings(t_now);
        self.poll_also(ctx, t_now);
        if self.screen == Screen::Help && t_now >= self.own_next {
            // Every 15 s is plenty for a line of text, and keeps Help idle.
            self.own_next = t_now + 15.0;
            self.measure_own_usage();
            ctx.repaint_in(15_000);
        }
        self.pair_logic(ctx, t_now);
        // Fixes moves on by itself a moment after Preflight sees the change,
        // and ends on the Deck once nothing important is left.
        if self.screen == Screen::Preflight
            && self.step == 3
            && self.detected.is_some()
            && t_now - self.detected_at > 2.5
        {
            self.act(ctx, "fix", "next");
        }
        // Remember that OBS has been connected once: after that, losing it is
        // a problem worth showing on every page.
        if self.obs_connected() && !self.st.hints_seen.iter().any(|h| h == "obs_seen") {
            self.st.hints_seen.push("obs_seen".into());
            self.st.save();
        }
        let now = ctx.time();
        // Watch for a recording automatically while on step 2.
        if self.screen == Screen::Preflight && self.step == 2 {
            let need = self.test_handle.is_none()
                && (self.test.is_none() || self.want_new_test)
                && now >= self.watch_retry_at;
            let connected = self.obs.as_ref().map(|o| o.connected).unwrap_or(false);
            if need && connected && self.scan.is_none() {
                self.start_test(ctx, false);
            }
        }
        // Light refresh on steps 2–4 so changes are noticed (not while minimized).
        let minimized = ctx.minimized();
        // Encoder panel: refresh every 5 seconds on Your setup and during a test.
        let measuring_now = self
            .test_handle
            .as_ref()
            .map(|h| h.phase() == Phase::Measuring)
            .unwrap_or(false);
        if let Some(list) = self.enc_watch.as_mut().and_then(|w| w.take()) {
            if measuring_now {
                for e in &list {
                    for s in &e.sessions {
                        if !self.encodes_seen.contains(s) {
                            self.encodes_seen.push(s.clone());
                        }
                    }
                }
            }
            self.encoders = list;
        }
        if !minimized
            && !self.enc_watch.as_ref().is_some_and(|w| w.busy())
            && now >= self.enc_next
            && (self.screen == Screen::Results || measuring_now)
            && let Some(hw) = self.hw.as_ref()
        {
            if self.enc_watch.is_none() {
                let c = ctx.clone();
                self.enc_watch = crate::encoders::Watcher::start(move || c.request_repaint());
            }
            if let Some(w) = self.enc_watch.as_mut() {
                w.ask(hw);
            }
            self.enc_next = now + 5.0;
        }
        let watching_change = self
            .confirm
            .as_ref()
            .map(|c| c.result.as_ref().map(|r| !r.0).unwrap_or(true))
            .unwrap_or(false);
        if !minimized
            && self.live.is_none()
            && ((self.screen == Screen::Preflight && self.step >= 2) || watching_change)
            && self
                .test_handle
                .as_ref()
                .map(|h| h.phase() != Phase::Measuring)
                .unwrap_or(true)
            && now >= self.poll_next
        {
            self.poll_next = now + 10.0;
            self.start_poll(ctx);
        }
        // Wake only when something is due. Background jobs (scan results, the
        // test's measuring seconds, polls, encoder readings) wake the window
        // themselves when they have news.
        if self.scan.is_some() {
            // The upload test's progress bar.
            ctx.repaint_in(1000);
        } else if !minimized
            && !measuring_now
            && self.live.is_none()
            && ((self.screen == Screen::Preflight && self.step >= 2) || watching_change)
        {
            // The next OBS and game check (none while measuring).
            let ms = ((self.poll_next - now).max(0.5) * 1000.0) as u64;
            ctx.repaint_in(ms);
        }
    }

    /// Every fix in this round is made, kept or optional-and-skipped, with
    /// no important one skipped.
    fn fixes_finished(&self) -> bool {
        !self.fix_queue.is_empty()
            && self.current_issue().is_none()
            && !self.fix_queue.iter().any(|i| {
                self.skipped.contains(&i.id)
                    && !analysis::is_optional(i)
                    && !self.fixed.contains(&i.id)
            })
    }

    pub fn on_exit(&mut self) {
        // Anything still waiting for Undo is removed now.
        self.finish_toast();
        self.st.save();
        log::info!("Closing");
    }
}
