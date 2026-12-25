# Stream Preflight

Check your game, OBS and stream before you go live.

Stream Preflight watches a short test while you play, then tells you the one thing to change next: in your game, in OBS, or on your PC. It reads settings and measures; it never changes anything for you.

Made for **CachyOS** (KDE Plasma recommended). Free, no account, no ads, no analytics.

| Dark | Light |
|---|---|
| ![Home, dark theme](docs/screenshots/home-dark.png) | ![Home, light theme](docs/screenshots/home-light.png) |

| Start a test | Test results | Live |
|---|---|---|
| ![Pick a test and see what else is running](docs/screenshots/test-start.png) | ![Results that explain what affected the test](docs/screenshots/test.png) | ![Live: bitrate, each output and whose problem it is](docs/screenshots/live.png) |

Dark or light follows your desktop; change it in **Settings › General**.

## Install (CachyOS)

Stream Preflight comes from the AUR, so your AUR helper installs it and keeps it up to date:

```sh
paru -S stream-preflight-bin   # the signed release build (or: yay -S stream-preflight-bin)
paru -S stream-preflight       # or build it from source
```

The `-bin` package checks the release's signature against the maintainer's keys before it installs. Both pull in Qt 6 and Kirigami (KDE's toolkit, which the window is built with). For KDE's own look on buttons and menus, also install `qqc2-desktop-style` (Plasma usually has it already). The PKGBUILDs live in [`packaging/aur`](packaging/aur).

**Installed beta.14 or earlier with the old one-line command?** Remove that copy first (your settings and history stay), then install from the AUR:

```sh
stream-preflight --uninstall
paru -S stream-preflight-bin
```

**Not on the AUR yet?** Until the package is published, install it from this repository instead (it does the same signature check):

```sh
git clone https://github.com/Matt-B-007/Stream-Preflight.git
cd Stream-Preflight/packaging/aur/stream-preflight-bin
makepkg -si
```

Stream Preflight is built and tested only on CachyOS. Other Arch-based systems may work but aren't supported, and there's no Windows or macOS version.

## Updates

Your AUR helper installs updates with the rest of your system (for example `paru -Syu`). Preflight also checks GitHub's public list of releases once a day and tells you when a new version is out (turn that off in **Settings › About**; **Skip this version** hides one). It only counts a release that has the program, `SHA256SUMS` and its signature. The `-bin` package checks that signature against the maintainer's keys (a main key and an offline backup key; either is accepted) before it installs. Your settings always stay.

**Betas** are named after the next version: `v0.1.0-beta.15` comes before `v0.1.0`.

## Command line

| Command | What it does |
|---|---|
| `stream-preflight --version` | Prints the version |
| `stream-preflight --self-test` | Checks that the program and its files are in order (`--quick` for the short version) |
| `stream-preflight --report` | Saves a bug report (same privacy rules as the app) and prints where |
| `stream-preflight --uninstall` | Removes a copy installed by the old one-line installer, keeping settings (`--delete-settings` removes those too). Asks first; `--yes` skips the question. An AUR install is removed with pacman instead (`sudo pacman -R stream-preflight-bin`) |
| `stream-preflight --help` | Lists these options |

Only one window opens at a time: starting Stream Preflight again brings the open window to the front.

### OBS setup

In OBS: **Tools › WebSocket Server Settings › Enable WebSocket server**. Copy the password into Preflight when it asks. Preflight only reads OBS; it never starts, stops or changes anything there.

## What it does

- **Deck**: one score (the weaker of how smoothly your last test ran and how good your settings are), four instruments for your game, OBS, PC and network, the next fixes and your last stream. New users get a Get started card they can do in any order. When nothing important is left, it says you're ready and shows a last look before you go live. A bar at the top shows OBS and your game; one problem line appears under it on every page when something needs you (OBS not reachable, a test waiting).
- **Test**: pick **Record only** (private) or **Stream and record** (tests your upload too, hidden from viewers with Twitch's bandwidth test or a YouTube unlisted stream). Play while OBS records; Preflight measures your GPU, CPU, encoder, skipped and dropped frames, and audio levels, and a checklist ticks itself.
- **Also running**: before a test, the programs that can affect a stream (downloads, cloud sync, music in Desktop Audio, voice chat, other recorders), read by program name only, never window titles.
- **Results that explain causes**: "Steam's download caused your dropped frames", "Spotify was in your stream", "Nothing else used the GPU encoder", each with the fix, plus the upload during a stream-and-record test.
- **Fixes**: one change at a time, ordered by your style (Competitive, Balanced or Cinematic). Each fix says what it gets you and exactly where the setting is; when Preflight sees the change in OBS it moves on by itself, and after the last one you're back on the Deck.
- **Details**: every setting Preflight read (OBS, game and PC) in one list you can search, with your games, saved setups, the last test's numbers and your settings before Preflight.
- **Live**: bitrate, where each output is going, dropped and skipped frames, and one plain message that says whether a problem is your upload or your PC.
- **History**: a summary after each stream (bitrate, dropped frames, what caused them and your recording), and everything you tested and changed.
- **Games**: profiles for popular games, plus an automatic reader for Unity, Unreal, Source and Godot games from Steam, Heroic, Lutris, Bottles, Epic and Game Pass, and Minecraft from any launcher.
- **Several platforms**: Twitch, YouTube and Kick, through OBS plugins or a restream service.
- **Two PCs**: connect to OBS on your streaming PC, with capture card checks (frame rate, resolution, colour range, MJPEG, HDR, refresh rate judder). **Paired mode** links Preflight on both PCs with a 6-digit code over your home network.
- **System tray**: the icon shows OBS not connected, ready, things to fix, testing or live, with notifications when a test finishes or a stream ends. **Start at login** (off by default) and **start in the tray**. On Wayland, where a window can't always hide itself, a small tray-only Preflight keeps watching OBS and opens the window when you click the icon.
- **Light while you game**: no redrawing while minimized or in the tray, and at most once a second while the game is in front. Help shows Preflight's own processor and memory use.
- **A native KDE window**: built with Kirigami on Qt 6, so it follows your desktop's scaling, fonts and accessibility settings.
- **Updates**: from the AUR, built from signed GitHub Releases. Preflight tells you when a new version is out.

## Keyboard

| Keys | What it does |
|---|---|
| Ctrl+K | Search for a page or command |
| Ctrl+, | Settings |
| ? | All shortcuts |
| Ctrl+Q | Quit |
| Ctrl+Enter | The main next step |
| Alt+1 … Alt+5 | Deck, Test, Fixes, Live, History |
| Alt+6 | Details |
| Tab, Space | Move between controls and press them |

Help, What's new, the tour and Report a problem are in the **?** menu, top right; the magnifier opens command search. Screen readers (Orca) hear each control's name and state.

## Where Preflight keeps its files

| What | Where |
|---|---|
| Settings, plus up to 5 automatic backups | `~/.config/stream-preflight` |
| History, past streams, preview frames, reports | `~/.local/share/stream-preflight` |
| Logs (1 MB per file, 3 kept) and crash notes | `~/.local/state/stream-preflight` |
| The program | `/usr/bin/stream-preflight` (from the AUR package) |

Versions up to beta.8 used `~/.config/streampreflight` and `~/.local/share/streampreflight`; they're moved automatically, and the old names become links so an older version still finds your settings. Preflight keeps its data in `~/.local/share` rather than `~/.cache` because history is worth keeping. Versions up to beta.14 put the program in `~/.local/bin`; `stream-preflight --uninstall` removes such a copy.

## Privacy

- Nothing is sent anywhere automatically, and there's no analytics.
- The only automatic network use: an optional daily update check (reads GitHub's public list of this project's releases), and an optional upload speed test during scans. If your PC's DNS can't find GitHub, the update check asks Cloudflare, then Google, for GitHub's address (only the name `api.github.com` is sent); **Settings › Privacy & data** turns that off. Both can be turned off in Settings.
- Never collected: stream keys, passwords, tokens, account names, emails, chat, audio, video, IP or MAC addresses, Wi-Fi names, serial numbers or product keys.
- Bug reports are saved on your PC for you to look at first, and **Report a problem** shows exactly what's in them. Home folders (`~`), user and PC names (`<user>`, `<host>`), Steam IDs (`<steamid>`), IP and MAC addresses (`<ip>`, `<mac>`), keys and tokens (`<secret>`), player names, and OBS scene and source names are removed. Reports and logs delete themselves after 14 days.
- The OBS password is stored in a file only you can read.
- Paired mode talks only to computers on your home network, and only after you've typed the code.
- **Also running** reads program names, never window titles, and which programs play sound, never what they play. Network use during a test is the whole PC's total, never which site.

The full statement is in [PRIVACY.md](PRIVACY.md); common questions are answered in [docs/FAQ.md](docs/FAQ.md).

## Safe by design

- Read-only: it never edits game or OBS settings. The only files it deletes are its own test recordings (when you choose to) and, when you uninstall, its own files.
- Anti-cheat friendly: no game memory access, no injection, no hooks.
- Never controls OBS.

## Building from source

Uses the Rust version pinned in `rust-toolchain.toml` (rustup installs it). Before uploading, run `sh scripts/check.sh`: it runs exactly what CI runs (formatting, clippy, build, tests, the program's self-test, dependency licences, shell scripts and GitHub's YAML files). It needs rustup, cargo-deny, shellcheck and PyYAML, and lists anything missing with the install command; on CachyOS: `sudo pacman -S --needed rustup qt6-declarative kirigami cargo-deny shellcheck python-yaml`, then `rustup toolchain install` in the project folder. Exit code 0 = passed, 1 = a check failed, 3 = only tools missing. The app's state and actions are in `src/appcore/`, the window is `src/gui/` and `qml/` (one file per page), and the colours are in `src/palette.rs` and `qml/Theme.qml`. Fonts and their licences are in `assets/fonts`.

```sh
cargo build --release
cargo test
```

Release builds are made in an Arch Linux container, against the same Qt and Kirigami packages CachyOS uses.

See [CONTRIBUTING.md](CONTRIBUTING.md) for how changes are made and [RELEASING.md](RELEASING.md) for how versions are published.

## Uninstall

Remove it with pacman: `sudo pacman -R stream-preflight-bin` (or `stream-preflight` if you built it from source). Your settings, history and logs in your home folder stay; delete `~/.config/stream-preflight`, `~/.local/share/stream-preflight` and `~/.local/state/stream-preflight` to remove them too. A copy installed by the old one-line installer (beta.14 and earlier) is removed with `stream-preflight --uninstall`. OBS and your games are never touched.

## Help and security

- Questions and problems: [SUPPORT.md](SUPPORT.md) and [docs/FAQ.md](docs/FAQ.md).
- Testing a beta: [docs/TESTER-BRIEF.md](docs/TESTER-BRIEF.md) and the checklist in [docs/TESTING.md](docs/TESTING.md).
- Security problems: please report them privately, as [SECURITY.md](SECURITY.md) explains.

## Licence

Stream Preflight is free software under the GNU General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
