// SPDX-License-Identifier: GPL-3.0-or-later
//! Which engine the game uses.

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Engine {
    Unity { company: String, product: String },
    Unreal { project: String },
    Source,
    Godot,
    Unknown,
}

impl Engine {
    pub fn label(&self) -> &'static str {
        match self {
            Engine::Unity { .. } => "Unity",
            Engine::Unreal { .. } => "Unreal",
            Engine::Source => "Source",
            Engine::Godot => "Godot",
            Engine::Unknown => "",
        }
    }
}

pub fn detect_engine(install: &Path, exe: &str) -> Engine {
    let Ok(rd) = std::fs::read_dir(install) else {
        return Engine::Unknown;
    };
    let entries: Vec<std::fs::DirEntry> = rd.flatten().collect();
    // Unity: "<Game>_Data/app.info" holds the company and product names,
    // which are also where Unity saves settings.
    for e in &entries {
        let n = e.file_name().to_string_lossy().to_string();
        if n.ends_with("_Data")
            && e.path().is_dir()
            && let Ok(t) = std::fs::read_to_string(e.path().join("app.info"))
        {
            let mut l = t.lines();
            let company = l.next().unwrap_or("").trim().to_string();
            let product = l.next().unwrap_or("").trim().to_string();
            if !product.is_empty() {
                return Engine::Unity { company, product };
            }
        }
    }
    let names: Vec<String> = entries
        .iter()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    let has = |n: &str| names.iter().any(|x| x.eq_ignore_ascii_case(n));
    if has("UnityPlayer.dll") || has("UnityPlayer.so") {
        return Engine::Unity {
            company: String::new(),
            product: String::new(),
        };
    }
    // Unreal: an "Engine" folder next to "<Project>/Binaries".
    if has("Engine") {
        for e in &entries {
            let n = e.file_name().to_string_lossy().to_string();
            if !n.eq_ignore_ascii_case("Engine") && e.path().join("Binaries").is_dir() {
                return Engine::Unreal { project: n };
            }
        }
        let stem = exe_stem(exe);
        if !stem.is_empty() {
            return Engine::Unreal { project: stem };
        }
    }
    if exe.to_lowercase().contains("-win64-shipping")
        || exe.to_lowercase().contains("-wingdk-shipping")
    {
        return Engine::Unreal {
            project: exe_stem(exe),
        };
    }
    // Source 2: game/bin; Source: <mod>/gameinfo.txt.
    if install.join("game/bin").is_dir()
        || entries.iter().any(|e| {
            e.path().join("gameinfo.txt").is_file() || e.path().join("gameinfo.gi").is_file()
        })
    {
        return Engine::Source;
    }
    if names.iter().any(|n| n.to_lowercase().ends_with(".pck")) {
        return Engine::Godot;
    }
    Engine::Unknown
}
