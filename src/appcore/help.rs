// SPDX-License-Identifier: GPL-3.0-or-later
//! Help: what to do if something goes wrong, and Preflight's own usage.

use super::*;
use serde_json::{Value, json};

impl App {
    // -----------------------------------------------------------------------
    // Help & report a problem

    /// Preflight's own CPU (share of the whole CPU) and memory.
    pub(super) fn measure_own_usage(&mut self) {
        let Ok(pid) = sysinfo::get_current_pid() else {
            return;
        };
        let first = self.own_sys.is_none();
        if first {
            self.own_sys = crate::hardware::new_system();
        }
        let Some(sys) = self.own_sys.as_mut() else {
            return;
        };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), false);
        if let Some(p) = sys.process(pid) {
            let cores = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1) as f32;
            // The first reading has no CPU time to compare with yet.
            if !first {
                self.own_usage = Some((p.cpu_usage() / cores, p.memory() as f32 / 1_048_576.0));
            }
        }
    }

    pub(super) fn snap_help(&mut self) -> Value {
        if self.clock >= self.own_next {
            self.own_next = self.clock + 15.0;
            self.measure_own_usage();
        }
        json!({
            "topics": HELP_TOPICS.iter().enumerate().map(|(i, (q, steps))| json!({"q": q, "steps": steps, "open": self.help_open == Some(i)})).collect::<Vec<_>>(),
            "glossary": super::connect::GLOSSARY.iter().map(|(t, m, _)| json!([t, m])).collect::<Vec<_>>(),
            "ffmpeg": crate::preview::ffmpeg_path().is_some(),
            "own": self.own_usage.map(|(c, m)| format!("Preflight itself is using {} and {m:.0} MB of memory right now.", crate::util::one_core(c))),
            "folders": crate::uninstall::own_folders().iter().map(|(w, p)| format!("{w}: {}", crate::util::scrub(&p.to_string_lossy()))).collect::<Vec<_>>(),
        })
    }
}

/// "What to do if…" in Help: question, steps.
pub(super) const HELP_TOPICS: [(&str, &[&str]); 6] = [
    (
        "OBS won't connect or asks for a password",
        &[
            "In OBS, open Tools › WebSocket Server Settings.",
            "Tick \"Enable WebSocket server\". Click \"Show Connect Info\" and copy the password.",
            "Paste it in Preflight's Settings › OBS & PCs. Preflight checks it straight away.",
            "Still nothing? Make sure OBS is open and the port matches (4455 unless you changed it).",
        ],
    ),
    (
        "My game isn't found, or says \"not launched yet\"",
        &[
            "Preflight reads a game's settings file, which only exists after you've launched the game once and changed a setting.",
            "Launch the game, open its graphics settings, change anything and change it back, then quit. Rescan in Preflight.",
            "Details › Your games shows exactly where Preflight looked.",
            "Games without a profile still get tested: Preflight finds them by their GPU use while you play.",
        ],
    ),
    (
        "The test won't start",
        &[
            "The test starts by itself when OBS starts recording. Check that the OBS line on the Test page says connected.",
            "If OBS is connected, press Record in OBS (and Start Streaming for a stream-and-record test).",
            "Play for at least 2 minutes so Preflight sees real game load.",
        ],
    ),
    (
        "The viewer preview is missing",
        &[
            "The preview needs ffmpeg, a free video tool. Install it with your package manager (sudo pacman -S ffmpeg), then restart Preflight.",
            "It also needs your test recording, so leave it where OBS saved it until the preview is made.",
            "\"Couldn't line up\" means the stream and recording frames didn't match. Run the test again with the same scene showing.",
        ],
    ),
    (
        "The upload test failed",
        &[
            "Preflight sends a few short bursts of data to measure your upload. A firewall, VPN or busy connection can stop it.",
            "Pause big downloads or uploads and try again: Details › Read again runs it once more.",
            "For a real Twitch measurement, run a stream-and-record test with ?bandwidthtest=true. Remove it afterwards: Preflight reminds you.",
        ],
    ),
    (
        "Something looks wrong",
        &[
            "Click \"This looks wrong\" next to it, or Report a problem above.",
            "The report has no passwords, stream keys, names or scene names. You can read it before you send it.",
            "If it only happens sometimes, turn on \"Record more detail\" in Settings › About, make it happen, then report.",
        ],
    ),
];
