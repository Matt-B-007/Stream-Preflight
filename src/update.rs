// SPDX-License-Identifier: GPL-3.0-or-later
//! Updates from GitHub Releases (github.com/Matt-B-007/Stream-Preflight).
//!
//! A release counts only when it has all three files:
//!   stream-preflight-bin.pkg.tar.zst   the pacman package
//!   SHA256SUMS                         its checksum
//!   SHA256SUMS.minisig                 a minisign signature of SHA256SUMS
//! Nothing installs by itself. "Install" downloads the three, checks the
//! signature (either of the two embedded public keys, and that it was made
//! for this version), then the checksum, then runs the new program's own
//! self-test. Only then does it hand the package to pacman, which asks for
//! your password through your desktop (pkexec). If any check fails, the
//! installed version is left alone.
//!
//! A check reads GitHub's public release list; nothing about you is sent.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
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

/// The package's file name in a release (scripts/make-package.sh makes it).
pub fn asset_name() -> &'static str {
    "stream-preflight-bin.pkg.tar.zst"
}

/// A version like 0.1.0-beta.8 (anything after a dash) is a beta.
pub fn is_beta_version(v: &str) -> bool {
    v.trim_start_matches('v').contains('-')
}

/// Newer than this version? An empty or unreadable one isn't.
pub fn is_newer(v: &str) -> bool {
    match (
        semver::Version::parse(v),
        semver::Version::parse(crate::util::VERSION),
    ) {
        (Ok(a), Ok(b)) => a > b,
        _ => false,
    }
}

/// GitHub's release list, or STREAM_PREFLIGHT_API (a test server). Any
/// source still has to carry a signature from one of the embedded keys.
pub fn api_url() -> Option<String> {
    if let Ok(u) = std::env::var("STREAM_PREFLIGHT_API") {
        return Some(u);
    }
    REPO.map(|r| format!("https://api.github.com/repos/{r}/releases?per_page=30"))
}

/// Installed by pacman (in /usr), which owns the program's files.
pub fn managed_install() -> bool {
    crate::util::own_exe().is_some_and(|p| p.starts_with("/usr/") || p.starts_with("/opt/"))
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
            "There's no stable version yet. Turn on betas in Settings › About to get them.".into()
        });
    };
    u.newer = if stable_even_if_older {
        v != current
    } else {
        v > current
    };
    Ok(u)
}

/// Checks a minisign signature of `data` against the trusted keys.
/// `tag` must be the version it was signed for, so an older signed release
/// can't be passed off as a newer one. Returns which key matched.
fn verify_signature(
    data: &[u8],
    sig_text: &str,
    tag: &str,
    keys: &[&str],
) -> Result<usize, String> {
    let sig = minisign_verify::Signature::decode(sig_text).map_err(|_| {
        "The update's signature file is damaged, so it wasn't installed.".to_string()
    })?;
    for (i, k) in keys.iter().enumerate() {
        if let Ok(pk) = minisign_verify::PublicKey::from_base64(k)
            && pk.verify(data, &sig, false).is_ok()
        {
            // The comment is covered by the signature too.
            return if sig.trusted_comment() == format!("Stream Preflight {tag}") {
                Ok(i)
            } else {
                Err("The update's signature is for another version, so it wasn't installed.".into())
            };
        }
    }
    Err("The update isn't signed by Stream Preflight's maintainer, so it wasn't installed.".into())
}

/// The checksum for `name` in a SHA256SUMS file ("<hash>  <name>" lines).
fn sum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut p = l.split_whitespace();
        let (h, n) = (p.next()?, p.next()?);
        (n.trim_start_matches('*') == name && h.len() == 64).then(|| h.to_lowercase())
    })
}

/// How the update is going, for Settings › About.
#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    Downloading,
    Checking,
    /// pacman is running, or waiting for your password.
    Installing,
    Done,
    /// Why it stopped. The installed version is unchanged unless it says so.
    Failed(String),
}

/// Whether the Install button can work for this copy; if not, what to do.
/// Asked of pacman once: it can't change while Preflight runs.
pub fn can_install() -> Result<(), String> {
    static ANSWER: OnceLock<Result<(), String>> = OnceLock::new();
    ANSWER.get_or_init(ask_can_install).clone()
}

fn ask_can_install() -> Result<(), String> {
    if !managed_install() {
        return Err("This copy wasn't installed with pacman, so Preflight can't update it. See the install steps.".into());
    }
    let exe = crate::util::own_exe().unwrap_or_default();
    let owner = Command::new("pacman")
        .arg("-Qqo")
        .arg(&exe)
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    install_rule(&owner)
}

fn install_rule(owner: &str) -> Result<(), String> {
    match owner {
        "stream-preflight-bin" => Ok(()),
        "stream-preflight" => {
            Err("You built this copy from source, so update it the same way.".into())
        }
        _ => Err(
            "pacman doesn't know this copy, so Preflight can't update it. See the install steps."
                .into(),
        ),
    }
}

fn download(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let e = |e: ureq::Error| format!("The download didn't finish: {e}. Try again.");
    agent(600)
        .get(url)
        .call()
        .map_err(e)?
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(e)
}

/// The package matches the checksum in a file signed for `tag`.
fn verify(pkg: &[u8], sums: &[u8], sig: &str, tag: &str, keys: &[&str]) -> Result<(), String> {
    verify_signature(sums, sig, tag, keys)?;
    let want = sum_for(&String::from_utf8_lossy(sums), asset_name())
        .ok_or("The signed checksums don't list the package, so it wasn't installed.")?;
    let got: String = Sha256::digest(pkg)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if got == want {
        Ok(())
    } else {
        Err(
            "The download doesn't match its signed checksum, so it wasn't installed. Try again."
                .into(),
        )
    }
}

/// Unpacks the new program next to the package and runs its self-test, so a
/// version that can't start here (it needs newer system libraries, say) never
/// replaces one that can.
fn try_program(dir: &Path, pkg: &Path, version: &str) -> Result<(), String> {
    let prog = dir.join("stream-preflight");
    let unpacked = File::create(&prog).ok().and_then(|f| {
        Command::new("bsdtar")
            .arg("-xOf")
            .arg(pkg)
            .arg("usr/bin/stream-preflight")
            .stdout(f)
            .stderr(Stdio::null())
            .status()
            .ok()
    });
    if !unpacked.is_some_and(|s| s.success()) {
        return Err("The update couldn't be unpacked, so it wasn't installed.".into());
    }
    let _ = std::fs::set_permissions(&prog, std::fs::Permissions::from_mode(0o700));
    let run = |args: &[&str]| {
        Command::new(&prog)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let Some(v) = run(&["--version"]) else {
        return Err("The new version can't start on your system yet, so it wasn't installed. Update your system first (sudo pacman -Syu), then try again.".into());
    };
    if v != version {
        return Err(format!(
            "The package holds version {v}, not {version}, so it wasn't installed."
        ));
    }
    match run(&["--self-test", "--quick"]) {
        Some(_) => Ok(()),
        None => {
            Err("The new version didn't pass its own self-test, so it wasn't installed.".into())
        }
    }
}

/// What pacman's or pkexec's answer means.
fn install_result(code: Option<i32>, stderr: &str) -> Result<(), String> {
    match code {
        Some(0) => Ok(()),
        Some(126) => Err("You closed the password prompt, so nothing was changed.".into()),
        Some(127) => Err("Your desktop couldn't ask for your password, so nothing was changed. The install steps work in a terminal.".into()),
        _ if stderr.contains("unable to lock database") => {
            Err("Another update is running (pacman is busy). Try again when it's done.".into())
        }
        _ => {
            let why = stderr
                .lines()
                .map(str::trim)
                .rfind(|l| l.starts_with("error:"))
                .unwrap_or("error: no reason given");
            Err(format!("pacman couldn't install it ({why})."))
        }
    }
}

/// Downloads, checks and installs `u`. Runs on its own thread; `say` gets
/// each step.
pub fn install(u: &UpdateInfo, say: &dyn Fn(Progress)) {
    let dir = crate::util::dirs().data.join("update");
    let _ = std::fs::remove_dir_all(&dir);
    let r = install_in(&dir, u, say);
    let _ = std::fs::remove_dir_all(&dir);
    match r {
        Ok(()) => {
            log::info!("Updated to {}", u.latest);
            say(Progress::Done);
        }
        Err(e) => {
            log::warn!("Update to {} stopped: {e}", u.latest);
            say(Progress::Failed(e));
        }
    }
}

fn install_in(dir: &Path, u: &UpdateInfo, say: &dyn Fn(Progress)) -> Result<(), String> {
    can_install()?;
    let (Some(a), Some(s), Some(g)) = (&u.asset_url, &u.sums_url, &u.sig_url) else {
        return Err("The release is missing a file. Try again in a few minutes.".into());
    };
    log::info!("Update to {}: downloading", u.latest);
    say(Progress::Downloading);
    let sums = download(s, 64 * 1024)?;
    let sig = download(g, 64 * 1024)?;
    let pkg = download(a, 200 * 1024 * 1024)?;
    say(Progress::Checking);
    let keys = PUBLIC_KEYS.map(|(_, k)| k);
    verify(&pkg, &sums, &String::from_utf8_lossy(&sig), &u.tag, &keys)?;
    log::info!("Update to {}: signature and checksum are valid", u.latest);
    let file = dir.join(asset_name());
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)))
        .and_then(|()| std::fs::write(&file, &pkg))
        .map_err(|e| format!("Couldn't save the download: {e}."))?;
    try_program(dir, &file, &u.latest)?;
    say(Progress::Installing);
    let o = Command::new("pkexec")
        .args(["/usr/bin/pacman", "-U", "--noconfirm"])
        .arg(&file)
        .stdin(Stdio::null())
        .env("LC_ALL", "C")
        .output();
    match o {
        Ok(o) => install_result(o.status.code(), &String::from_utf8_lossy(&o.stderr)),
        Err(_) => install_result(Some(127), ""),
    }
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
    const ALL: [&str; 3] = ["stream-preflight-bin.pkg.tar.zst", SUMS, SIG];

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
            release(
                "v9.0.0-beta.2",
                true,
                &["stream-preflight-bin.pkg.tar.zst", SUMS]
            ), // no signature yet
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
        let only = serde_json::json!([release(
            "v9.0.0",
            false,
            &["stream-preflight-arch.gz", SUMS, SIG]
        )]);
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
    fn installs_only_what_was_signed_for_this_version() {
        let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let other = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let (ours, theirs) = (kp.pk.to_base64(), other.pk.to_base64());
        let pkg = b"the package";
        let sums = format!(
            "{}  {}\n",
            Sha256::digest(pkg)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            asset_name()
        );
        let sums = sums.as_bytes();
        let sig = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            sums,
            Some("Stream Preflight v1.0.0"),
            None,
        )
        .unwrap()
        .into_string();
        let both: [&str; 2] = [&theirs, &ours];
        assert_eq!(verify(pkg, sums, &sig, "v1.0.0", &both), Ok(()));
        assert_eq!(verify_signature(sums, &sig, "v1.0.0", &both), Ok(1));
        let why = |r: Result<(), String>| r.unwrap_err();
        assert!(why(verify(b"another", sums, &sig, "v1.0.0", &both)).contains("checksum"));
        assert!(why(verify(pkg, b"changed", &sig, "v1.0.0", &both)).contains("isn't signed"));
        assert!(why(verify(pkg, sums, &sig, "v1.0.0", &[&theirs])).contains("isn't signed"));
        assert!(why(verify(pkg, sums, "garbage", "v1.0.0", &both)).contains("damaged"));
        // An older release under a newer name.
        assert!(why(verify(pkg, sums, &sig, "v1.0.1", &both)).contains("another version"));
    }

    #[test]
    fn install_answers_in_plain_words() {
        assert_eq!(install_result(Some(0), ""), Ok(()));
        let e = |c, t| install_result(c, t).unwrap_err();
        assert!(e(Some(126), "").contains("closed the password prompt"));
        assert!(e(Some(127), "").contains("couldn't ask"));
        assert!(
            e(
                Some(1),
                "error: failed to init transaction (unable to lock database)"
            )
            .contains("pacman is busy")
        );
        assert!(
            e(Some(1), "warning: x\nerror: failed to commit transaction\n")
                .contains("failed to commit")
        );
        assert!(install_rule("stream-preflight-bin").is_ok());
        assert!(
            install_rule("stream-preflight")
                .unwrap_err()
                .contains("from source")
        );
        assert!(install_rule("").is_err());
    }

    #[test]
    fn checksum_lines() {
        let s = "1111111111111111111111111111111111111111111111111111111111111111  install.sh\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA *stream-preflight-linux.gz\n";
        assert_eq!(
            sum_for(s, "stream-preflight-linux.gz").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert!(sum_for(s, "missing").is_none());
        assert!(is_newer("99.0.0") && !is_newer("0.0.1") && !is_newer(""));
        assert!(!is_newer(crate::util::VERSION));
        assert!(is_beta_version("v0.1.0-beta.8") && !is_beta_version("0.1.0"));
    }
}
