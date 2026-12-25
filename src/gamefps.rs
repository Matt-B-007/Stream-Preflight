// SPDX-License-Identifier: GPL-3.0-or-later
//! The game's own frame rate, measured without touching the game.
//!
//! - If the player already logs with MangoHud, its CSV log from the test is
//!   read afterwards. Preflight never loads MangoHud itself.
//! - Otherwise the app asks "About what FPS do you get?".

use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct Measured {
    pub fps: f32,
    pub source: String,
}

/// Something measuring during the test.
pub struct Job {
    started: std::time::SystemTime,
}

pub fn start() -> Job {
    Job {
        started: std::time::SystemTime::now(),
    }
}

/// Stops measuring and returns the game's average FPS, if any source had it.
/// `exes` are the game's process names (e.g. "cyberpunk2077.exe").
pub fn finish(job: Job, exes: &[String]) -> Option<Measured> {
    let _ = exes;
    mangohud_fps(job.started)
}

// ---------------------------------------------------------------------------
// MangoHud log written during the test

fn mangohud_fps(started: std::time::SystemTime) -> Option<Measured> {
    let file = mangohud_logs()
        .into_iter()
        .filter(|(_, m)| *m >= started)
        .max_by_key(|(_, m)| *m)
        .map(|(p, _)| p)?;
    let text = std::fs::read_to_string(&file).ok()?;
    let fps = mangohud_avg(&text)?;
    log::info!("Game FPS from MangoHud log: {fps:.0}");
    Some(Measured {
        fps,
        source: "MangoHud log".into(),
    })
}

/// Average of the fps column of a MangoHud CSV log.
pub fn mangohud_avg(text: &str) -> Option<f32> {
    let mut col = None;
    let mut sum = 0.0f64;
    let mut n = 0u64;
    for line in text.lines() {
        let cols: Vec<&str> = line.split(',').map(|c| c.trim()).collect();
        if col.is_none() {
            col = cols.iter().position(|c| c.eq_ignore_ascii_case("fps"));
            continue;
        }
        if let Some(v) = col
            .and_then(|c| cols.get(c))
            .and_then(|v| v.parse::<f64>().ok())
            && v > 0.0
            && v < 2000.0
        {
            sum += v;
            n += 1;
        }
    }
    (n >= 5).then(|| (sum / n as f64) as f32)
}

fn mangohud_logs() -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(h) = crate::util::home_dir() {
        let cfg = h.join(".config/MangoHud");
        if let Ok(rd) = std::fs::read_dir(&cfg) {
            for e in rd.flatten() {
                if e.path().extension().map(|x| x == "conf").unwrap_or(false)
                    && let Ok(t) = std::fs::read_to_string(e.path())
                {
                    for l in t.lines() {
                        if let Some(v) = l.trim().strip_prefix("output_folder") {
                            let v = v.trim_start_matches([' ', '=']).trim();
                            let p = if let Some(r) = v.strip_prefix("~/") {
                                h.join(r)
                            } else {
                                PathBuf::from(v)
                            };
                            dirs.push(p);
                        }
                    }
                }
            }
        }
        dirs.push(h.clone());
    }
    if let Ok(env) = std::env::var("MANGOHUD_CONFIG") {
        for part in env.split(',') {
            if let Some(v) = part.trim().strip_prefix("output_folder=") {
                dirs.push(PathBuf::from(v));
            }
        }
    }
    dirs.push(PathBuf::from("/tmp"));
    let mut out = Vec::new();
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".csv")
                    && !name.ends_with("_summary.csv")
                    && let Ok(m) = e.metadata().and_then(|m| m.modified())
                {
                    out.push((p, m));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn mangohud_csv() {
        let t = "os,cpu,gpu,ram,kernel,driver,cpuscheduler\nArch,Ryzen,RTX,64,6.x,570,\nfps,frametime,cpu_load,gpu_load\n100,10,20,90\n110,9,20,90\n90,11,20,90\n100,10,20,90\n100,10,20,90\n";
        let v = super::mangohud_avg(t).unwrap();
        assert!((v - 100.0).abs() < 0.1);
    }
}
