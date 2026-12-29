// SPDX-License-Identifier: GPL-3.0-or-later
//! Two PCs: roles, paired mode and the two-PC settings cards.

use super::*;
use serde_json::{Value, json};

impl App {
    pub(super) fn role(&self) -> crate::twopc::Role {
        crate::twopc::Role::from_str(&self.st.pc_role)
    }

    pub(super) fn obs_remote(&self) -> bool {
        !crate::twopc::is_local_host(&self.st.obs_host)
    }

    /// Paired mode: start or stop the link, swap numbers, and measure along.
    pub(super) fn pair_logic(&mut self, ctx: &Ctx, now: f64) {
        use crate::twopc::Role;
        let role = self.role();
        let want = match role {
            Role::Streaming if self.st.paired || self.pair_offer => "host",
            Role::Gaming if self.st.paired || self.pair_try => "client",
            _ => "",
        };
        if want != self.pairing_kind {
            self.pairing = None;
            self.pairing_kind = "";
            if !want.is_empty() {
                let token = if self.st.paired {
                    crate::config::load_pair_secret()
                } else {
                    None
                };
                let started = if want == "host" {
                    crate::pairing::start_host(token, ctx.waker())
                } else {
                    crate::pairing::start_client(self.st.obs_host.clone(), token, ctx.waker())
                };
                match started {
                    Ok(p) => {
                        self.pairing = Some(p);
                        self.pairing_kind = want;
                    }
                    Err(e) => {
                        self.pair_status = e;
                        self.pair_offer = false;
                    }
                }
            }
        }
        let Some(p) = &self.pairing else { return };
        if now - self.side_at < 1.0 {
            return;
        }
        self.side_at = now;
        let measuring = self
            .test_handle
            .as_ref()
            .map(|h| h.phase() == Phase::Measuring)
            .unwrap_or(false);
        let fixes = |place: &[analysis::Place]| -> Vec<String> {
            self.analysis
                .issues
                .iter()
                .filter(|i| {
                    place.contains(&analysis::place_of(&i.id))
                        && !self.st.kept_issues.contains(&i.id)
                })
                .map(|i| {
                    i.options
                        .iter()
                        .find(|o| o.suggested)
                        .map(|o| match o.changes.as_slice() {
                            // "Bicubic" alone doesn't say which setting.
                            [c] if o.name.split_whitespace().count() <= 3 => {
                                format!("Set {} to {}", c.setting, c.to)
                            }
                            _ => o.name.clone(),
                        })
                        .unwrap_or_else(|| i.title.clone())
                })
                .take(8)
                .collect()
        };
        let mut new_token = None;
        let mut monitor_hz = None;
        let mut got_side_test = None;
        let mut side_sample = false;
        if let Ok(mut g) = p.state.lock() {
            if self.pairing_kind == "host" {
                if measuring && g.my_stream.test_id != self.test_counter {
                    // A new test started.
                }
                g.my_stream = crate::pairing::StreamSide {
                    obs_connected: self.obs.as_ref().map(|o| o.connected).unwrap_or(false),
                    live: self.live.is_some(),
                    kbps: self.live.as_ref().and_then(|l| l.kbps),
                    skipped_pct: self.live.as_ref().map(|l| l.dropped_pct),
                    encoder_busy: self
                        .encoders
                        .iter()
                        .filter_map(|e| e.busy)
                        .fold(None, |a: Option<f32>, b| Some(a.map_or(b, |a| a.max(b)))),
                    cpu: 0.0,
                    measuring,
                    test_id: self.test_counter,
                    fixes: fixes(&[analysis::Place::Obs]),
                };
                if let Some((gs, _)) = &g.peer_game {
                    monitor_hz = Some(gs.monitor_hz);
                    if let Some(t) = &gs.test
                        && t.test_id == self.test_counter
                        && self.side_test.as_ref().map(|s| s != t).unwrap_or(true)
                    {
                        got_side_test = Some(t.clone());
                    }
                }
                if g.code.is_none() && self.pair_offer && g.new_token.is_none() && g.token.is_some()
                {
                    self.pair_offer = false;
                }
            } else {
                side_sample = true;
                let peer_measuring = g
                    .peer_stream
                    .as_ref()
                    .filter(|(_, at)| at.elapsed().as_secs() < 10)
                    .map(|(s, _)| (s.measuring, s.test_id));
                match (peer_measuring, &mut self.side_measure) {
                    (Some((true, id)), None) => {
                        log::info!(
                            "Paired mode: the streaming PC started a test; measuring this PC too"
                        );
                        self.side_measure = Some(crate::pairing::SideMeasure {
                            test_id: id,
                            started: Some(std::time::Instant::now()),
                            game: self
                                .games
                                .iter()
                                .find(|x| x.running)
                                .map(|x| x.name.clone()),
                            ..Default::default()
                        });
                    }
                    (Some((false, _)), Some(m)) | (None, Some(m)) => {
                        g.my_game.test = Some(m.summary());
                        self.side_measure = None;
                    }
                    _ => {}
                }
                g.my_game.game = self
                    .games
                    .iter()
                    .find(|x| x.running)
                    .map(|x| x.name.clone());
                g.my_game.monitor_hz = self.st.monitor_hz;
                g.my_game.fixes = fixes(&[analysis::Place::Game, analysis::Place::Pc]);
            }
            if let Some(t) = g.new_token.take() {
                new_token = Some(t);
            }
            if !g.status.is_empty() {
                self.pair_status = g.status.clone();
            }
        }
        // Gaming PC: a light reading of this PC every 2 s while paired.
        if side_sample && (now as u64).is_multiple_of(2) {
            let mon = self
                .side_monitor
                .get_or_insert_with(crate::hardware::Monitor::new);
            let s = mon.sample(0.0);
            if let Some(m) = &mut self.side_measure {
                if let Some(gp) = s.gpu {
                    m.gpu.push(gp);
                }
                m.cpu.push(s.cpu);
            }
            if let Some(p) = &self.pairing
                && let Ok(mut g) = p.state.lock()
            {
                g.my_game.gpu = s.gpu;
                g.my_game.gpu_temp = s.gpu_temp;
                g.my_game.cpu = s.cpu;
            }
        }
        if let Some(t) = new_token {
            crate::config::save_pair_secret(&t);
            self.st.paired = true;
            self.st.paired_name = if self.pairing_kind == "host" {
                "Gaming PC".into()
            } else {
                "Streaming PC".into()
            };
            self.st.save();
            self.pair_offer = false;
            self.pair_try = false;
            self.pair_code_input.clear();
        }
        if let Some(hz) = monitor_hz
            && hz != self.st.other_monitor_hz
        {
            self.st.other_monitor_hz = hz;
            self.recompute();
        }
        if let Some(t) = got_side_test {
            log::info!("Paired mode: got the gaming PC's numbers for this test");
            self.side_test = Some(t);
        }
    }

    /// Streaming PC: show a new code. Gaming PC: send the typed code.
    pub(super) fn pair_now(&mut self, ctx: &Ctx) {
        match self.role() {
            crate::twopc::Role::Streaming => {
                self.pair_offer = true;
                self.pair_logic(ctx, f64::MAX);
                if let Some(p) = &self.pairing
                    && let Ok(mut g) = p.state.lock()
                {
                    g.code = Some((crate::pairing::new_code(), std::time::Instant::now(), 5));
                    g.status = "Type this code in Preflight on your gaming PC".into();
                }
            }
            crate::twopc::Role::Gaming => {
                let code: String = self
                    .pair_code_input
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if code.len() != 6 {
                    self.pair_status = "The code has 6 digits.".into();
                    return;
                }
                self.pair_try = true;
                self.pair_logic(ctx, f64::MAX);
                if let Some(p) = &self.pairing
                    && let Ok(mut g) = p.state.lock()
                {
                    g.pair_with = Some(code);
                    g.status = "Pairing…".into();
                }
            }
            crate::twopc::Role::One => {}
        }
    }

    /// The code on screen (streaming PC), if any.
    pub(super) fn pair_code(&self) -> Option<String> {
        self.pairing.as_ref().and_then(|p| {
            p.state.lock().ok().and_then(|g| {
                g.code
                    .as_ref()
                    .filter(|c| c.1.elapsed().as_secs() < 300)
                    .map(|c| c.0.clone())
            })
        })
    }

    /// The other PC's latest numbers, if it was heard from in the last 15 seconds.
    pub(super) fn peer_line(&self) -> Option<String> {
        let p = self.pairing.as_ref()?;
        let g = p.state.lock().ok()?;
        if let Some((gs, at)) = g
            .peer_game
            .as_ref()
            .filter(|(_, at)| at.elapsed().as_secs() < 15)
        {
            let _ = at;
            return Some(format!(
                "Gaming PC: {} · GPU {} · CPU {:.0}% · monitor {} Hz",
                gs.game.clone().unwrap_or_else(|| "no game running".into()),
                gs.gpu
                    .map(|v| format!("{v:.0}%"))
                    .unwrap_or_else(|| "–".into()),
                gs.cpu,
                gs.monitor_hz
            ));
        }
        if let Some((ss, _)) = g
            .peer_stream
            .as_ref()
            .filter(|(_, at)| at.elapsed().as_secs() < 15)
        {
            return Some(format!(
                "Streaming PC: OBS {} · {} · encoder {}",
                if ss.obs_connected {
                    "connected"
                } else {
                    "not open"
                },
                if ss.live {
                    ss.kbps
                        .map(|k| format!("live at {k:.0} kbps"))
                        .unwrap_or_else(|| "live".into())
                } else {
                    "not live".into()
                },
                ss.encoder_busy
                    .map(|v| format!("{v:.0}% busy"))
                    .unwrap_or_else(|| "–".into())
            ));
        }
        None
    }

    /// The other PC's open fixes, labelled for the combined view.
    pub(super) fn peer_fixes(&self) -> Vec<String> {
        let Some(p) = self.pairing.as_ref() else {
            return Vec::new();
        };
        let Ok(g) = p.state.lock() else {
            return Vec::new();
        };
        if let Some((gs, _)) = &g.peer_game {
            return gs.fixes.clone();
        }
        if let Some((ss, _)) = &g.peer_stream {
            return ss.fixes.clone();
        }
        Vec::new()
    }

    /// "On your gaming PC": what the paired PC has left to fix, or null.
    pub(super) fn peer_fixes_card(&self) -> Value {
        let fixes = self.peer_fixes();
        // The streaming PC only sends OBS fixes; a gaming PC that reads that
        // OBS itself already lists them.
        let same = self.role() == crate::twopc::Role::Gaming && self.obs_connected();
        if fixes.is_empty() || same {
            return Value::Null;
        }
        let which = match self.role() {
            crate::twopc::Role::Gaming => "streaming",
            _ => "gaming",
        };
        json!({"title": format!("On your {which} PC"), "rows": fixes})
    }

    pub(super) fn unpair(&mut self) {
        self.pairing = None;
        self.pairing_kind = "";
        self.pair_offer = false;
        self.st.paired = false;
        self.st.paired_name.clear();
        self.st.save();
        crate::config::forget_pair_secret();
        self.pair_status = "Unpaired".into();
        log::info!("Paired mode: unpaired");
    }
}
