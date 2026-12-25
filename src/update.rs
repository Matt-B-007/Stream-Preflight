// SPDX-License-Identifier: GPL-3.0-or-later
//! Updates from GitHub Releases (github.com/Matt-B-007/Stream-Preflight).
//!
//! A release counts only when it has all three files:
//!   stream-preflight-arch.gz    the program
//!   SHA256SUMS                  its checksum
//!   SHA256SUMS.minisig          a minisign signature of SHA256SUMS
//! Installing checks the signature (either of the two embedded public keys),
//! then the checksum, unpacks the program, runs its `--self-test --quick`,
//! keeps the current program for "Go back", and only then swaps it in. A
//! release without a valid signature is treated as "not available yet".
//!
//! A check reads GitHub's public release list; nothing about you is sent.

use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;

/// "owner/repo" on GitHub.
pub const REPO: Option<&str> = Some("Matt-B-007/Stream-Preflight");

/// The maintainer's minisign public keys. A signature from either is accepted.
/// PRIMARY signs in GitHub Actions; BACKUP is kept offline for emergencies.
pub const PUBLIC_KEYS: [(&str, &str); 2] = [
    (
        "primary",
        "RWQcs3jtP2jTiAMafwQX8UwciSjOH4o9tQcCVvYl2NkdnOeVupKPlhvC",
    ),
    (
        "backup",
        "RWRObC9qlP598z1kmTFw7W+TKYKk3w2/63qWyRWkvRSkqGwGEgjmOlGe",
    ),
];

pub const SUMS: &str = "SHA256SUMS";
pub const SIG: &str = "SHA256SUMS.minisig";

#[derive(Clone, Debug, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub newer: bool,
    pub notes: String,
    /// The release page ("What's new").
    pub url: String,
    pub prerelease: bool,
    pub tag: String,
    pub asset_url: Option<String>,
    pub sums_url: Option<String>,
    pub sig_url: Option<String>,
}

/// The program's file name in a release, for this computer.
pub fn asset_name() -> &'static str {
    // Built on Arch for the stream-preflight-bin AUR package. (Not named
    // stream-preflight-linux.gz, so beta.14's self-updater doesn't offer it.)
    "stream-preflight-arch.gz"
}

/// A version like 0.1.0-beta.8 (anything after a dash) is a beta.
pub fn is_beta_version(v: &str) -> bool {
    v.trim_start_matches('v').contains('-')
}

/// GitHub's release list, or STREAM_PREFLIGHT_API (a test server). Any
/// source still has to carry a signature from one of the embedded keys.
pub fn api_url() -> Option<String> {
    if let Ok(u) = std::env::var("STREAM_PREFLIGHT_API") {
        return Some(u);
    }
    REPO.map(|r| format!("https://api.github.com/repos/{r}/releases?per_page=30"))
}

/// Installed by a package manager (in /usr): updates come from it instead.
pub fn managed_install() -> Option<String> {
    let me = std::env::current_exe().ok()?;
    let s = me.to_string_lossy();
    (s.starts_with("/usr/") || s.starts_with("/opt/")).then(|| {
        "Stream Preflight was installed by your package manager, so update it there (for example: paru -Syu stream-preflight).".to_string()
    })
}

/// Falls back to public DNS if the system's DNS can't find GitHub.
fn agent(secs: u64) -> ureq::Agent {
    crate::doh::agent(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(secs)))
            .user_agent(format!("StreamPreflight/{}", crate::util::VERSION))
            .build(),
    )
}

pub fn check(beta: bool) -> Result<UpdateInfo, String> {
    pick(beta, false)
}

fn pick(beta: bool, stable_even_if_older: bool) -> Result<UpdateInfo, String> {
    let url = api_url().ok_or("Update checks are off in this build.")?;
    let body = match agent(15).get(&url).header("Accept", "application/vnd.github+json").call() {
        Ok(mut r) => r.body_mut().read_to_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::StatusCode(403)) | Err(ureq::Error::StatusCode(429)) => {
            return Err("GitHub is limiting checks right now. Try again in an hour.".into())
        }
        Err(ureq::Error::StatusCode(404)) => {
            return Err("GitHub couldn't find the release list. If the repository is private, updates can't be checked.".into())
        }
        Err(e) => return Err(format!("Couldn't reach GitHub: {e}. Check your internet connection and try again.")),
    };
    choose(&body, beta, stable_even_if_older)
}

/// Picks the right release from GitHub's JSON (kept apart from the network for testing).
pub fn choose(json: &str, beta: bool, stable_even_if_older: bool) -> Result<UpdateInfo, String> {
    let current = semver::Version::parse(crate::util::VERSION).map_err(|e| e.to_string())?;
    let list: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("GitHub sent something unexpected: {e}"))?;
    let mut best: Option<(semver::Version, UpdateInfo)> = None;
    let mut unsigned = 0;
    for r in list.as_array().into_iter().flatten() {
        if r["draft"].as_bool() == Some(true) {
            continue;
        }
        let tag = r["tag_name"].as_str().unwrap_or("");
        let Ok(v) = semver::Version::parse(tag.trim_start_matches('v')) else {
            continue;
        };
        let pre = r["prerelease"].as_bool().unwrap_or(false) || !v.pre.is_empty();
        if pre && !beta {
            continue;
        }
        let asset = |name: &str| {
            r["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|a| a["name"].as_str() == Some(name))
                .and_then(|a| a["browser_download_url"].as_str())
                .map(String::from)
        };
        let (a, s, g) = (asset(asset_name()), asset(SUMS), asset(SIG));
        // Never offer a release whose program, checksum or signature is missing.
        if a.is_none() || s.is_none() || g.is_none() {
            unsigned += 1;
            continue;
        }
        let info = UpdateInfo {
            current: current.to_string(),
            latest: v.to_string(),
            newer: false,
            notes: r["body"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(4000)
                .collect(),
            url: r["html_url"].as_str().unwrap_or("").to_string(),
            prerelease: pre,
            tag: tag.to_string(),
            asset_url: a,
            sums_url: s,
            sig_url: g,
        };
        if best.as_ref().map(|(b, _)| v > *b).unwrap_or(true) {
            best = Some((v, info));
        }
    }
    let Some((v, mut u)) = best else {
        return Err(if unsigned > 0 {
            "The newest release isn't ready yet (its signed files aren't there). Try again in a few minutes.".into()
        } else if beta {
            "There are no releases on GitHub yet.".into()
        } else {
            "There's no stable version yet. Turn on Beta in Settings › Updates to get betas.".into()
        });
    };
    u.newer = if stable_even_if_older {
        v != current
    } else {
        v > current
    };
    Ok(u)
}

// The AUR package checks signatures itself; this is kept so the tests can
// check the embedded keys against signed files.
#[cfg(test)]
/// Checks a minisign signature of `data` against the trusted keys.
/// Returns which key matched.
pub fn verify_signature(data: &[u8], sig_text: &str, keys: &[String]) -> Result<usize, String> {
    let sig = minisign_verify::Signature::decode(sig_text).map_err(|_| {
        "The update's signature file is damaged, so it wasn't installed.".to_string()
    })?;
    for (i, k) in keys.iter().enumerate() {
        if let Ok(pk) = minisign_verify::PublicKey::from_base64(k)
            && pk.verify(data, &sig, false).is_ok()
        {
            return Ok(i);
        }
    }
    Err("The update isn't signed by Stream Preflight's maintainer, so it wasn't installed.".into())
}

#[cfg(test)]
/// The checksum for `name` in a SHA256SUMS file ("<hash>  <name>" lines).
pub fn sum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut p = l.split_whitespace();
        let (h, n) = (p.next()?, p.next()?);
        (n.trim_start_matches('*') == name && h.len() == 64).then(|| h.to_lowercase())
    })
}

/// Where versions up to beta.14 kept the version from before an update (removed on uninstall).
pub fn previous_dir() -> PathBuf {
    crate::util::dirs().data.join("previous")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, pre: bool, files: &[&str]) -> serde_json::Value {
        serde_json::json!({
            "tag_name": tag, "prerelease": pre, "draft": false, "html_url": format!("https://x/{tag}"), "body": "notes",
            "assets": files.iter().map(|f| serde_json::json!({"name": f, "browser_download_url": format!("https://x/{tag}/{f}")})).collect::<Vec<_>>()
        })
    }
    const ALL: [&str; 3] = ["stream-preflight-arch.gz", SUMS, SIG];

    #[test]
    fn embedded_keys_parse() {
        for (name, k) in PUBLIC_KEYS {
            assert!(
                minisign_verify::PublicKey::from_base64(k).is_ok(),
                "{name} key"
            );
        }
    }

    #[test]
    fn picks_signed_releases_only() {
        let list = serde_json::json!([
            release("v9.0.0-beta.2", true, &["stream-preflight-arch.gz", SUMS]), // no signature yet
            release("v9.0.0-beta.1", true, &ALL),
            release("v8.0.0", false, &ALL),
        ]);
        let u = choose(&list.to_string(), true, false).unwrap();
        assert_eq!(
            u.latest, "9.0.0-beta.1",
            "the unsigned newer beta is skipped"
        );
        assert!(u.newer && u.prerelease);
        assert_eq!(
            u.sig_url.as_deref(),
            Some("https://x/v9.0.0-beta.1/SHA256SUMS.minisig")
        );
        let s = choose(&list.to_string(), false, false).unwrap();
        assert_eq!((s.latest.as_str(), s.prerelease), ("8.0.0", false));
        // Only unsigned releases: "not ready yet".
        let only = serde_json::json!([release("v9.0.0", false, &["stream-preflight-arch.gz"])]);
        assert!(
            choose(&only.to_string(), true, false)
                .unwrap_err()
                .contains("isn't ready yet")
        );
        // Drafts never count.
        let mut d = release("v9.9.9", false, &ALL);
        d["draft"] = serde_json::json!(true);
        assert!(choose(&serde_json::json!([d]).to_string(), true, false).is_err());
    }

    #[test]
    fn switch_back_to_stable_offers_older() {
        let list = serde_json::json!([release("v0.0.1", false, &ALL)]);
        assert!(choose(&list.to_string(), false, true).unwrap().newer);
        assert!(!choose(&list.to_string(), false, false).unwrap().newer);
    }

    #[test]
    fn signatures_from_either_key() {
        let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let other = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let data = b"abc  stream-preflight-linux.gz\n";
        let sig = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            &data[..],
            Some("Stream Preflight test"),
            None,
        )
        .unwrap()
        .into_string();
        let ours = kp.pk.to_base64();
        let theirs = other.pk.to_base64();
        assert_eq!(
            verify_signature(data, &sig, &[ours.clone(), theirs.clone()]),
            Ok(0)
        );
        assert_eq!(
            verify_signature(data, &sig, &[theirs.clone(), ours.clone()]),
            Ok(1),
            "the second key works too"
        );
        assert!(
            verify_signature(data, &sig, &[theirs]).is_err(),
            "a stranger's signature is refused"
        );
        assert!(
            verify_signature(b"changed", &sig, std::slice::from_ref(&ours)).is_err(),
            "changed data is refused"
        );
        assert!(verify_signature(data, "garbage", &[ours]).is_err());
    }

    #[test]
    fn checksum_lines() {
        let s = "1111111111111111111111111111111111111111111111111111111111111111  install.sh\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA *stream-preflight-linux.gz\n";
        assert_eq!(
            sum_for(s, "stream-preflight-linux.gz").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert!(sum_for(s, "missing").is_none());
        assert!(is_beta_version("v0.1.0-beta.8") && !is_beta_version("0.1.0"));
    }
}
