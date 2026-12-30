# Next builds

## beta.16: cleanup only (built 2026-12-12)

A refactor with no behaviour changes, kept apart from features so any bug can be traced to one or the other. Done: 2, 3, 4 (with optional chaining in QML rather than Rust defaults), 5 (no unwraps were left outside tests; JSON keys were already consistent), and the Linux self-updater code. **Still open: 1**, because the Windows window can't be compiled or checked here; it waits on the Windows decision below.

1. **One app core for both windows.** Make the Windows egui window draw from `src/appcore`'s snapshot and actions, then remove the copied logic in `src/app` (about 5,000 lines; `app/state.rs` and `appcore/state.rs` share about 1,240 lines).
2. **Send only what changed.** Split the snapshot into shell, page and dialogs, and send each part to QML only when it changes, so a running test (countdown every second) costs less CPU.
3. **Split the biggest files.** `analysis.rs` (6,300 lines) and `autoread.rs` (3,000) into folders by topic: encoder, network, each game's settings reader.
4. **Always send every field.** Rust fills every snapshot field, with empty defaults, so the QML can drop most of its `!!(…)` and `x ? x.y : ""` guards (about 300).
5. **Small tidy-ups.** Replace the `unwrap()` calls in `analysis.rs` and `autoread.rs` (about 30) with handled errors, and make the JSON keys consistent.

## beta.25: one answer, the Live strip, self-measuring recordings (built 2026-12-29)

Mockups E to H of https://claude.ai/artifact/SdV79hMsx4XDnMEytvEu5s, built as one version at the owner's request. Kept from before though the mockup left them out: the Test tab, and a small score on the Deck. Still open: whether the Test tab can go once measuring by itself has proven itself, and measuring from the tray when Preflight starts hidden at login (the small tray-only copy can't measure).

## beta.24: updates from GitHub (built 2026-12-29)

The packages aren't on the AUR, so nothing could update Preflight. Done: a signed pacman package on each release and an Install button. Still open: whether to publish on the AUR too.

## beta.23: a calmer flow (built 2026-12-29)

Mockup: the bottom row of https://claude.ai/artifact/SdV79hMsx4XDnMEytvEu5s, approved 2026-12-29. Done: Get started alone on first run, Fixes led by the change, Later and Don't suggest again, Live before you stream, no repeated tip on Test. Kept from before though the mockup left it out: **Hide** on Get started.

Next: no more features before 1.0. Real testing (docs/TESTING.md) with OBS, a game, the tray and an NVIDIA card, and watching one streamer use it without help.

## beta.22: every page gives the same answer (built 2026-12-29)

Done: see the changelog.

## beta.19: bug reports and numbers that agree (built 2026-12-28)

Done: see the changelog.

## beta.20: tidy-up (built 2026-12-28)

Done: screens named as they show, one file per page, `games.rs` split, unused fields removed, shared components, one plural helper. How it was checked: every page's data was compared with beta.19's on three profiles (fixes to make, everything fixed, live).

## beta.21: old-version code removed (built 2026-12-28)

Done: the folder move from beta.8 and earlier, and the `~/.local/bin` lookup from beta.14 and earlier.

## beta.17: simpler layout (built 2026-12-12)

Done: 1–12. Differences from the mockup: the Ready page's go-live checks (mic, game audio, capture, webcam, other recorders, manual ticks) moved to a **Before you go live** card on the Deck so none are lost; History opens streams only (tests in the list aren't clickable yet); the tour stays, with updated text. Per-game style moved from the top bar to the game chip's menu. Not in this build: one tray process (needs KDE Wayland testing) and the shared core for Windows (dropped in beta.18: CachyOS only).

Changes what users see, so it's its own build. Mockup: https://claude.ai/artifact/SdV79hMsx4XDnMEytvEu5s (Stream Preflight: simpler layout). Approved 2026-12-12.

1. **Five pages on the rail:** Deck, Test, Fixes, Live, History. Settings stays behind the gear.
2. **Deck: one score, one main button.** No Next bar repeating the page's button. Links: Test again, Details.
3. **Ready page removed.** When the last fix is in, Fixes returns to the Deck, which turns green and says "Ready to go live", with "Check with a short test" and Details. The Twitch bandwidth-test check stays as an amber Deck banner until you click It's off.
4. **Test start: shorter.** Remember my choice, Quick check, Notify and Sound fold into one Options line. Left: the test choice, the OBS steps, what else is running.
5. **Test result: a short verdict** and one button (Start the fixes). Other programs get one line each. Every number moves to Details; the viewer preview and the test recording (with Delete) are links.
6. **Fixes moves on by itself.** Preflight already re-reads OBS: when the setting changes, it ticks the step and opens the next. "I changed it" stays only for what Preflight can't see (game settings). Keep as is, Skip and "Why? and other ways" stay. Still read-only.
7. **Details replaces Setup:** one searchable list of every setting, grouped OBS / game / PC, filtered All / To look at / Kept, with Fix this and Fix it after all. Beside it: your games, saved setups, settings before Preflight, Copy all as text. The settings score lives here.
8. **History: a list, then one item.** Streams and tests in one list (All / Streams / Tests); the selected one shows grade, bitrate graph, three numbers, moments and what to change. Saved setups and settings before Preflight move to Details.
9. **Live: one status line** that says whose problem it is (your upload or your PC), in green, amber or red. No separate pill, no Minimize bar. Bitrate graph shows the target line. Tiles: Dropped (your internet), Skipped (your PC), Game, CPU.
10. **Settings: six tabs:** General (how and where you stream, Fine-tune folded, monitor), Look, OBS & PCs, Notifications & tray, Privacy & data, About (updates, self-test, logs). Kept settings and games move to Details. The folder list lives in Privacy & data only (Help links to it).
11. **Get started: two steps** (Connect OBS, How you stream), then the Deck's button runs the first test. Games are found automatically. The tour is probably not needed.
12. **Not mocked yet:** problem states (OBS disconnected, no game running, test didn't start: one sentence, one button, same place on every page), a quieter top bar (game and OBS status only), and tray menu and notification wording to match the app ("Ready to go live", "Your upload is struggling").

Every removal or merge above was approved on 2026-12-12; anything new found while building still needs an OK first.

## Also before 1.0 (from the cleanup review)

- **Tray-only mode** (`traymode.rs`, second process with `tray.pid` and `tray.handoff`) exists because the old window couldn't hide itself on Wayland. A Qt window can, so one process may be enough. Test on KDE Wayland first; behaviour change, so beta.17 or later.
- ~~**Self-updater code on Linux**~~ Done in beta.16: download, swap and rollback are built only for Windows.
- ~~**Windows egui window**~~ Removed in beta.18: Stream Preflight is made for CachyOS only.
