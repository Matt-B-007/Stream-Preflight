// SPDX-License-Identifier: GPL-3.0-or-later
//! "Also running": the other programs that can affect a stream, and what
//! they did during a test. Read-only, and private by design:
//! - programs are matched by their process name only, never window titles;
//! - sound is checked through the list of playing audio streams, keeping only
//!   the program's name (never the song, video or page title);
//! - network use is the whole PC's total from /proc/net/dev, never per site.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Game stores and launchers (Steam, Heroic...): big downloads.
    Downloader,
    /// Cloud sync (Dropbox, Nextcloud...): uploads in the background.
    Sync,
    /// Torrent programs: upload to other people.
    Torrent,
    /// System updates being installed.
    Updates,
    /// Voice chat (Discord...).
    Voice,
    Browser,
    Music,
    /// Another recorder that uses the GPU encoder.
    Recorder,
    #[default]
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    #[default]
    Fine,
    Check,
}

/// One program and what it's doing, for the "Also running" list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    pub name: String,
    pub kind: Kind,
    pub level: Level,
    /// A few words: "Downloading", "Playing sound", "Idle".
    pub status: String,
}

/// Known programs: (process name, friendly name, kind). Exact names, so
/// "steam" doesn't match "steamwebhelper" twice.
const KNOWN: &[(&str, &str, Kind)] = &[
    ("steam", "Steam", Kind::Downloader),
    ("heroic", "Heroic", Kind::Downloader),
    ("lutris", "Lutris", Kind::Downloader),
    ("epicgameslauncher.exe", "Epic Games", Kind::Downloader),
    ("battle.net.exe", "Battle.net", Kind::Downloader),
    ("ea app", "EA app", Kind::Downloader),
    ("dropbox", "Dropbox", Kind::Sync),
    ("nextcloud", "Nextcloud", Kind::Sync),
    ("megasync", "MEGA", Kind::Sync),
    ("insync", "Insync", Kind::Sync),
    ("syncthing", "Syncthing", Kind::Sync),
    ("onedrive", "OneDrive", Kind::Sync),
    ("onedriver", "OneDrive", Kind::Sync),
    ("qbittorrent", "qBittorrent", Kind::Torrent),
    ("transmission-gtk", "Transmission", Kind::Torrent),
    ("transmission-qt", "Transmission", Kind::Torrent),
    ("transmission-daemon", "Transmission", Kind::Torrent),
    ("deluge", "Deluge", Kind::Torrent),
    ("ktorrent", "KTorrent", Kind::Torrent),
    ("pacman", "System updates", Kind::Updates),
    ("packagekitd", "System updates", Kind::Updates),
    ("dnf", "System updates", Kind::Updates),
    ("apt", "System updates", Kind::Updates),
    ("flatpak", "Flatpak updates", Kind::Updates),
    ("discord", "Discord", Kind::Voice),
    ("vesktop", "Discord", Kind::Voice),
    ("webcord", "Discord", Kind::Voice),
    ("teamspeak", "TeamSpeak", Kind::Voice),
    ("mumble", "Mumble", Kind::Voice),
    ("firefox", "Firefox", Kind::Browser),
    ("firefox-bin", "Firefox", Kind::Browser),
    ("librewolf", "LibreWolf", Kind::Browser),
    ("zen", "Zen", Kind::Browser),
    ("zen-bin", "Zen", Kind::Browser),
    ("chrome", "Chrome", Kind::Browser),
    ("chromium", "Chromium", Kind::Browser),
    ("brave", "Brave", Kind::Browser),
    ("vivaldi-bin", "Vivaldi", Kind::Browser),
    ("opera", "Opera", Kind::Browser),
    ("msedge", "Edge", Kind::Browser),
    ("spotify", "Spotify", Kind::Music),
    ("tidal-hifi", "TIDAL", Kind::Music),
    ("strawberry", "Strawberry", Kind::Music),
    ("elisa", "Elisa", Kind::Music),
    ("rhythmbox", "Rhythmbox", Kind::Music),
    ("gpu-screen-recorder", "GPU Screen Recorder", Kind::Recorder),
    (
        "simplescreenrecorder",
        "SimpleScreenRecorder",
        Kind::Recorder,
    ),
    ("kooha", "Kooha", Kind::Recorder),
    ("medal", "Medal", Kind::Recorder),
];

/// The friendly name and kind of a process name, if it's one we know.
pub fn known(process: &str) -> Option<(&'static str, Kind)> {
    let p = process.to_lowercase();
    KNOWN
        .iter()
        .find(|(k, _, _)| p == *k)
        .map(|(_, n, kind)| (*n, *kind))
}

/// Total bytes received and sent by the PC's real network adapters. Skips
/// loopback, containers, bridges and VPN tunnels (their traffic also goes
/// through the real adapter, so counting both would double it).
pub fn net_bytes() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/net/dev").ok()?;
    Some(parse_net_dev(&text))
}

fn parse_net_dev(text: &str) -> (u64, u64) {
    const SKIP: [&str; 10] = [
        "lo",
        "docker",
        "veth",
        "br-",
        "virbr",
        "vnet",
        "tun",
        "wg",
        "tailscale",
        "zt",
    ];
    let (mut rx, mut tx) = (0u64, 0u64);
    for line in text.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface.trim();
        if SKIP.iter().any(|s| iface.starts_with(s)) {
            continue;
        }
        let f: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if f.len() >= 9 {
            rx += f[0];
            tx += f[8];
        }
    }
    (rx, tx)
}

/// Programs playing sound right now, by program name only. Uses PipeWire's
/// PulseAudio interface; empty when it isn't available.
pub fn playing_audio() -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        let out = std::process::Command::new("pactl")
            .args(["-f", "json", "list", "sink-inputs"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output();
        match out {
            Ok(o) if o.status.success() => parse_sink_inputs(&String::from_utf8_lossy(&o.stdout)),
            _ => Vec::new(),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Keeps only the program name of each playing (not paused) stream.
fn parse_sink_inputs(json: &str) -> Vec<String> {
    let mut v = Vec::new();
    let Ok(serde_json::Value::Array(list)) = serde_json::from_str::<serde_json::Value>(json) else {
        return v;
    };
    for s in list {
        if s["corked"].as_bool().unwrap_or(false) || s["mute"].as_bool().unwrap_or(false) {
            continue;
        }
        let p = &s["properties"];
        let name = p["application.process.binary"]
            .as_str()
            .or_else(|| p["application.name"].as_str())
            .unwrap_or("")
            .to_lowercase();
        if !name.is_empty() && !v.contains(&name) {
            v.push(name);
        }
    }
    v
}

/// What the PC is doing now, gathered once.
#[derive(Clone, Debug, Default)]
pub struct Now {
    /// Process names with CPU use (from `hardware::running_process_names`).
    pub procs: Vec<(String, f32)>,
    /// Programs playing sound.
    pub audio: Vec<String>,
    /// The whole PC's network use, in kbps.
    pub rx_kbps: u32,
    pub tx_kbps: u32,
    /// OBS's own upload, in kbps (0 when it isn't streaming).
    pub obs_tx_kbps: u32,
}

/// Downloads above this (kbps) count as "downloading".
const DOWNLOADING_KBPS: u32 = 15_000;
/// Uploads above OBS's own by this much (kbps) count as "something else is uploading".
const OTHER_UPLOAD_KBPS: u32 = 1_500;

/// The "Also running" list: each known program once, the worst state first.
pub fn scan(now: &Now) -> Vec<Seen> {
    let mut out: Vec<Seen> = Vec::new();
    let playing = |friendly: &str| {
        now.audio.iter().any(|a| {
            known(a).map(|k| k.0) == Some(friendly) || a.contains(&friendly.to_lowercase())
        })
    };
    let downloaders: Vec<&str> = now
        .procs
        .iter()
        .filter_map(|(p, _)| known(p).filter(|k| k.1 == Kind::Downloader).map(|k| k.0))
        .collect();
    let other_up = now.tx_kbps.saturating_sub(now.obs_tx_kbps);
    for (p, cpu) in &now.procs {
        let Some((name, kind)) = known(p) else {
            continue;
        };
        let cpu_of = |n: &str| -> f32 {
            now.procs
                .iter()
                .filter(|(q, _)| known(q).map(|k| k.0) == Some(n))
                .map(|(_, c)| *c)
                .sum()
        };
        let (level, status) = match kind {
            Kind::Downloader => {
                // Busy, or the PC is downloading and it's the only store open.
                let sole = downloaders.iter().all(|d| *d == name);
                if cpu_of(name) >= 25.0 || (sole && now.rx_kbps >= DOWNLOADING_KBPS) {
                    (Level::Check, "Downloading".to_string())
                } else {
                    (Level::Fine, "Idle".to_string())
                }
            }
            Kind::Sync | Kind::Torrent if other_up >= OTHER_UPLOAD_KBPS => (
                Level::Check,
                format!("Uploading about {:.1} Mbps", other_up as f32 / 1000.0),
            ),
            Kind::Torrent => (Level::Check, "Can upload at any time".to_string()),
            Kind::Sync => (Level::Fine, "Idle".to_string()),
            Kind::Updates => (Level::Check, "Installing updates".to_string()),
            Kind::Recorder => (Level::Check, "Also records with the GPU".to_string()),
            Kind::Music | Kind::Browser if playing(name) => {
                (Level::Check, "In Desktop Audio".to_string())
            }
            Kind::Voice if playing(name) => (Level::Fine, "Voice in Desktop Audio".to_string()),
            _ => (Level::Fine, "Fine".to_string()),
        };
        let _ = cpu;
        match out.iter_mut().find(|s| s.name == name) {
            Some(s) => {
                if level > s.level {
                    s.level = level;
                    s.status = status;
                }
            }
            None => out.push(Seen {
                name: name.to_string(),
                kind,
                level,
                status,
            }),
        }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.level));
    out
}

/// One plain line on what a program means for the stream.
pub fn explain(s: &Seen) -> &'static str {
    match (s.kind, s.level) {
        (Kind::Downloader, Level::Check) => {
            "A big download can slow your upload too. Pause it while you stream."
        }
        (Kind::Downloader, Level::Fine) => "Not downloading right now.",
        (Kind::Music, Level::Check) => "Viewers will hear it, and music can get your VODs muted.",
        (Kind::Browser, Level::Check) => "Playing sound, so Desktop Audio picks it up.",
        (Kind::Music | Kind::Browser, Level::Fine) => "Open, not playing anything.",
        (Kind::Voice, _) => "Voice chat uses very little.",
        (Kind::Sync, Level::Check) => "Uploading, which takes upload your stream needs.",
        (Kind::Sync, Level::Fine) => "Not syncing right now.",
        (Kind::Torrent, _) => "Torrents upload to other people. Pause it while you stream.",
        (Kind::Updates, _) => "Installing updates uses disk and network. Let it finish first.",
        (Kind::Recorder, _) => "Also uses the GPU encoder, which can cause skipped frames.",
        (Kind::Other, _) => "",
    }
}

/// One 5-second reading during a test.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Moment {
    pub t: f32,
    pub rx_kbps: u32,
    pub tx_kbps: u32,
    pub obs_tx_kbps: u32,
    /// Frames the stream had dropped so far (network), all stream outputs.
    pub stream_dropped: u64,
    pub stream_total: u64,
    /// Programs that were busy (Check) at this moment, by friendly name.
    pub busy: Vec<String>,
}

/// Something else that affected the test, in plain words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cause {
    pub level: Level,
    pub title: String,
    pub body: String,
    /// What to do, when there's something to do.
    pub fix: Option<String>,
}

/// What the test needs to explain causes.
pub struct CauseInput<'a> {
    pub moments: &'a [Moment],
    /// Every program seen during the test (worst state kept).
    pub seen: &'a [Seen],
    pub streamed: bool,
    /// OBS's Desktop Audio picked up sound.
    pub desktop_heard: bool,
    /// Programs other than OBS that used the GPU encoder.
    pub other_encoders: Vec<String>,
}

fn join_names(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        _ => format!("{} and {}", v[..v.len() - 1].join(", "), v[v.len() - 1]),
    }
}

/// Explains what else affected the test, worst first. Never blames a
/// program without evidence: drops are tied to a download only when they
/// happened while the PC was downloading.
pub fn causes(i: &CauseInput) -> Vec<Cause> {
    let mut v: Vec<Cause> = Vec::new();
    let named = |k: Kind| -> Vec<String> {
        i.seen
            .iter()
            .filter(|s| s.kind == k)
            .map(|s| s.name.clone())
            .collect()
    };
    // Dropped frames against downloads, interval by interval.
    let mut drop_rx = (0u64, 0u32);
    let mut clean_rx = (0u64, 0u32);
    let mut drop_busy: Vec<String> = Vec::new();
    for w in i.moments.windows(2) {
        let d = w[1].stream_dropped.saturating_sub(w[0].stream_dropped);
        if d > 0 {
            drop_rx.0 += w[1].rx_kbps as u64;
            drop_rx.1 += 1;
            for b in &w[1].busy {
                if !drop_busy.contains(b) {
                    drop_busy.push(b.clone());
                }
            }
        } else {
            clean_rx.0 += w[1].rx_kbps as u64;
            clean_rx.1 += 1;
        }
    }
    let first = i.moments.first();
    let last = i.moments.last();
    let (dropped, total) = match (first, last) {
        (Some(a), Some(b)) => (
            b.stream_dropped.saturating_sub(a.stream_dropped),
            b.stream_total.saturating_sub(a.stream_total),
        ),
        _ => (0, 0),
    };
    let pct = if total > 0 {
        dropped as f32 * 100.0 / total as f32
    } else {
        0.0
    };
    let avg = |x: (u64, u32)| {
        if x.1 > 0 {
            (x.0 / x.1 as u64) as u32
        } else {
            0
        }
    };
    let downloading_when_dropped = drop_rx.1 > 0
        && avg(drop_rx) >= DOWNLOADING_KBPS
        && avg(drop_rx) >= avg(clean_rx).saturating_mul(2).max(1);
    let downloaders: Vec<String> = drop_busy
        .iter()
        .filter(|b| named(Kind::Downloader).contains(b) || named(Kind::Updates).contains(b))
        .cloned()
        .collect();
    if i.streamed && dropped > 0 && pct >= 0.1 && downloading_when_dropped {
        let who = if downloaders.is_empty() {
            "A download".to_string()
        } else {
            format!("{}'s download", join_names(&downloaders))
        };
        v.push(Cause {
            level: Level::Check,
            title: format!("{who} caused your dropped frames."),
            body: format!(
                "The stream dropped {dropped} frames ({pct:.1}%), all while the PC was downloading about {:.0} Mbps. A big download fills your connection, so the stream's upload has to wait.",
                avg(drop_rx) as f32 / 1000.0
            ),
            fix: Some(if downloaders.iter().any(|d| d == "Steam") {
                "Pause the download in Steam's Downloads page, or turn off Steam › Settings › Downloads › Allow downloads during gameplay.".into()
            } else {
                "Pause the download while live.".into()
            }),
        });
    } else if i.streamed && pct >= 0.5 {
        v.push(Cause {
            level: Level::Check,
            title: "Nothing else on this PC caused the dropped frames.".into(),
            body: format!(
                "The stream dropped {dropped} frames ({pct:.1}%) without a download or upload running alongside. That points to your connection or the route to the server."
            ),
            fix: Some("Try a different server in OBS, or a wired connection.".into()),
        });
    } else if !i.streamed {
        let busy_dl: Vec<String> = i
            .seen
            .iter()
            .filter(|s| {
                s.level == Level::Check && matches!(s.kind, Kind::Downloader | Kind::Updates)
            })
            .map(|s| s.name.clone())
            .collect();
        if !busy_dl.is_empty() {
            v.push(Cause {
                level: Level::Check,
                title: format!("{} was downloading during the test.", join_names(&busy_dl)),
                body: "This test only recorded, so it couldn't show the effect on your upload. When you go live, a big download can cause dropped frames.".into(),
                fix: Some("Pause downloads while live, or run a stream-and-record test to check.".into()),
            });
        }
    }
    // Upload outside OBS.
    let ups: Vec<u32> = i
        .moments
        .iter()
        .map(|m| m.tx_kbps.saturating_sub(m.obs_tx_kbps))
        .collect();
    let busy_up = ups.iter().filter(|u| **u >= OTHER_UPLOAD_KBPS).count();
    if !ups.is_empty() && busy_up * 10 >= ups.len() * 3 {
        let mean = ups.iter().map(|u| *u as u64).sum::<u64>() / ups.len() as u64;
        let mut who = named(Kind::Torrent);
        who.extend(named(Kind::Sync));
        v.push(Cause {
            level: Level::Check,
            title: if who.is_empty() {
                format!("Something else uploaded about {:.1} Mbps during the test.", mean as f32 / 1000.0)
            } else {
                format!("{} uploaded about {:.1} Mbps during the test.", join_names(&who), mean as f32 / 1000.0)
            },
            body: "That's upload your stream can't use. Preflight only sees the PC's total, not which program, so check cloud sync, torrents and backups.".into(),
            fix: Some("Pause it while live.".into()),
        });
    }
    // Sound from music players and browsers in Desktop Audio.
    if i.desktop_heard {
        let loud: Vec<String> = i
            .seen
            .iter()
            .filter(|s| matches!(s.kind, Kind::Music | Kind::Browser) && s.level == Level::Check)
            .map(|s| s.name.clone())
            .collect();
        if !loud.is_empty() {
            v.push(Cause {
                level: Level::Check,
                title: format!("{} was in your stream.", join_names(&loud)),
                body: "It played sound while OBS's Desktop Audio was on, so viewers would hear it too. Copyrighted music can get streams muted or VODs taken down.".into(),
                fix: Some("Pause it while live, or capture only the game's sound with a per-app audio capture (for example the obs-pipewire-audio-capture plugin).".into()),
            });
        }
    }
    // Other programs on the GPU encoder.
    let mut enc = i.other_encoders.clone();
    for s in i.seen.iter().filter(|s| s.kind == Kind::Recorder) {
        if !enc.contains(&s.name) {
            enc.push(s.name.clone());
        }
    }
    if enc.is_empty() {
        v.push(Cause {
            level: Level::Fine,
            title: "Nothing else used the GPU encoder.".into(),
            body: "OBS had it to itself.".into(),
            fix: None,
        });
    } else {
        v.push(Cause {
            level: Level::Check,
            title: format!("{} also used the GPU encoder.", join_names(&enc)),
            body: "Sharing the encoder can cause skipped frames in OBS.".into(),
            fix: Some("Close it, or turn off its recording, while live.".into()),
        });
    }
    // Everything else that was open made no difference.
    let blamed: Vec<String> = v.iter().map(|c| c.title.clone()).collect();
    let harmless: Vec<String> = i
        .seen
        .iter()
        .filter(|s| s.level == Level::Fine && !blamed.iter().any(|t| t.contains(&s.name)))
        .map(|s| {
            if s.kind == Kind::Voice {
                format!("{} voice", s.name)
            } else {
                s.name.clone()
            }
        })
        .collect();
    if !harmless.is_empty() {
        v.push(Cause {
            level: Level::Fine,
            title: format!("{} made no difference.", join_names(&harmless)),
            body: "They were open during the test without affecting it.".into(),
            fix: None,
        });
    }
    v.sort_by_key(|c| std::cmp::Reverse(c.level));
    v
}

/// "Steam, Spotify, Discord and Firefox", for "Tested with ... open".
pub fn open_names(seen: &[Seen]) -> String {
    join_names(&seen.iter().map(|s| s.name.clone()).collect::<Vec<_>>())
}

/// Merges a new reading into the list seen so far, keeping each program's
/// worst state.
pub fn merge(into: &mut Vec<Seen>, now: Vec<Seen>) {
    for s in now {
        match into.iter_mut().find(|x| x.name == s.name) {
            Some(x) => {
                if s.level > x.level {
                    *x = s;
                }
            }
            None => into.push(s),
        }
    }
    into.sort_by_key(|s| std::cmp::Reverse(s.level));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now(procs: &[(&str, f32)], audio: &[&str], rx: u32, tx: u32, obs: u32) -> Now {
        Now {
            procs: procs.iter().map(|(n, c)| (n.to_string(), *c)).collect(),
            audio: audio.iter().map(|s| s.to_string()).collect(),
            rx_kbps: rx,
            tx_kbps: tx,
            obs_tx_kbps: obs,
        }
    }

    #[test]
    fn names_only_and_states() {
        let s = scan(&now(
            &[
                ("steam", 3.0),
                ("steamwebhelper", 1.0),
                ("spotify", 2.0),
                ("discord", 4.0),
                ("firefox", 9.0),
                ("bash", 1.0),
            ],
            &["spotify"],
            40_000,
            6_500,
            6_200,
        ));
        let get = |n: &str| s.iter().find(|x| x.name == n).cloned().unwrap();
        assert_eq!(get("Steam").status, "Downloading");
        assert_eq!(get("Spotify").level, Level::Check);
        assert_eq!(get("Discord").level, Level::Fine);
        assert_eq!(get("Firefox").level, Level::Fine);
        assert!(!s.iter().any(|x| x.name.contains("bash")));
        // Check items come first.
        assert_eq!(s[0].level, Level::Check);
        // An idle Steam is fine.
        let s = scan(&now(&[("steam", 2.0)], &[], 500, 100, 0));
        assert_eq!(s[0].status, "Idle");
    }

    #[test]
    fn pactl_keeps_program_names_only() {
        let j = r#"[{"corked":false,"mute":false,"properties":{"application.name":"Spotify","application.process.binary":"spotify","media.name":"Secret Song Title"}},
                   {"corked":true,"properties":{"application.process.binary":"firefox","media.name":"A Page"}}]"#;
        let v = parse_sink_inputs(j);
        assert_eq!(v, vec!["spotify".to_string()]);
        assert!(!format!("{v:?}").contains("Secret"));
    }

    #[test]
    fn net_dev_skips_loopback_and_tunnels() {
        let t = "Inter-|   Receive |  Transmit\n face |bytes packets errs drop fifo frame compressed multicast|bytes packets errs drop fifo colls carrier compressed\n    lo: 900 1 0 0 0 0 0 0 900 1 0 0 0 0 0 0\n enp5s0: 1000 2 0 0 0 0 0 0 2000 3 0 0 0 0 0 0\n  wg0: 500 1 0 0 0 0 0 0 500 1 0 0 0 0 0 0\n";
        assert_eq!(parse_net_dev(t), (1000, 2000));
    }

    fn m(t: f32, rx: u32, dropped: u64, total: u64, busy: &[&str]) -> Moment {
        Moment {
            t,
            rx_kbps: rx,
            tx_kbps: 6200,
            obs_tx_kbps: 6100,
            stream_dropped: dropped,
            stream_total: total,
            busy: busy.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn steam_busy() -> Seen {
        Seen {
            name: "Steam".into(),
            kind: Kind::Downloader,
            level: Level::Check,
            status: "Downloading".into(),
        }
    }

    #[test]
    fn drops_blamed_on_download_only_with_evidence() {
        let seen = vec![
            steam_busy(),
            Seen {
                name: "Discord".into(),
                kind: Kind::Voice,
                ..Default::default()
            },
        ];
        let moments = vec![
            m(0.0, 500, 0, 0, &[]),
            m(5.0, 600, 0, 300, &[]),
            m(10.0, 45_000, 40, 600, &["Steam"]),
            m(15.0, 50_000, 90, 900, &["Steam"]),
            m(20.0, 700, 90, 1200, &[]),
        ];
        let c = causes(&CauseInput {
            moments: &moments,
            seen: &seen,
            streamed: true,
            desktop_heard: false,
            other_encoders: vec![],
        });
        assert!(c[0].title.starts_with("Steam's download caused"), "{c:?}");
        assert!(
            c.iter()
                .any(|x| x.title == "Discord voice made no difference.")
        );
        assert!(
            c.iter()
                .any(|x| x.title == "Nothing else used the GPU encoder.")
        );
        // Same drops with no download: the connection, not Steam.
        let quiet: Vec<Moment> = moments
            .iter()
            .map(|x| Moment {
                rx_kbps: 600,
                busy: vec![],
                ..x.clone()
            })
            .collect();
        let c = causes(&CauseInput {
            moments: &quiet,
            seen: &seen,
            streamed: true,
            desktop_heard: false,
            other_encoders: vec![],
        });
        assert!(c[0].title.starts_with("Nothing else on this PC"), "{c:?}");
        assert!(!c.iter().any(|x| x.title.contains("Steam's download")));
    }

    #[test]
    fn music_in_desktop_audio_and_encoder_sharing() {
        let seen = vec![Seen {
            name: "Spotify".into(),
            kind: Kind::Music,
            level: Level::Check,
            status: "Playing sound".into(),
        }];
        let c = causes(&CauseInput {
            moments: &[],
            seen: &seen,
            streamed: false,
            desktop_heard: true,
            other_encoders: vec!["Discord".into()],
        });
        assert!(c.iter().any(|x| x.title == "Spotify was in your stream."));
        assert!(
            c.iter()
                .any(|x| x.title == "Discord also used the GPU encoder.")
        );
        // Without Desktop Audio, Spotify isn't in the stream.
        let c = causes(&CauseInput {
            moments: &[],
            seen: &seen,
            streamed: false,
            desktop_heard: false,
            other_encoders: vec![],
        });
        assert!(!c.iter().any(|x| x.title.contains("in your stream")));
    }

    #[test]
    fn record_only_test_mentions_download_without_blaming_drops() {
        let c = causes(&CauseInput {
            moments: &[],
            seen: &[steam_busy()],
            streamed: false,
            desktop_heard: false,
            other_encoders: vec![],
        });
        assert_eq!(c[0].title, "Steam was downloading during the test.");
    }
}
