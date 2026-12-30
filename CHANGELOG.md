# Changelog

## v0.1.0-beta.25

One plain answer on the Deck, a strip for a small screen while you stream, and recordings that measure themselves. From approved mockups. How problems are found and which fixes are suggested hasn't changed.

**The Deck**

- **One word instead of a ring:** **Not yet**, **Almost** or **Go**. The score stays, small, under it.
- **Fix this first** beside it: the change, why, and **Show me how**, which opens Fixes at that fix, also when you had left it for later.
- **Your last change worked** (or made no clear difference, or didn't help): the next stream or test after a fix is compared with the one before it, with both numbers. Upload fixes are only judged by a stream. Tests are only compared in the same game. Fixes no number can judge, like colours or your mic, don't get a result.
- **Preflight checklist:** one line each for your game, encoder, upload and mic, then anything to look at in OBS and your own ticks. It replaces the four tiles, **Fix next** and **Before you go live**. What isn't known is a dashed circle, never a tick.
- What you changed today is in **History**.

**Live**

- **Shrink to a strip:** the window becomes a wide, low strip with how it's going in a word or two, whose problem it is, your bitrate and lost frames. On a wide, low screen it fills the screen. Esc or the button brings the full window back.
- While your bitrate is low it says so, instead of "dipped about 0:01 ago".

**Recordings**

- **Measure every recording by itself** (off until you turn it on; Test, or **Settings › OBS & PCs**). Press record in OBS and Preflight measures the first 10 minutes. Under a minute, or with no game running, it isn't judged and your last result stays. If you start streaming, it's left to Live. While this is on, none of your recordings is ever offered for deletion.

**Corrected**

- Live said your upload hadn't been tested after a stream had already shown it was fine.
- After a crash, the same message showed twice.
- "...at 4500 kbps, and you're set to 4500" no longer repeats the number.

## v0.1.0-beta.24

Preflight can install its own updates from GitHub again, as a normal pacman package.

- **Install button.** Click **Update available** at the top, or go to **Settings › About**. Preflight downloads the new version, then pacman installs it and your desktop asks for your password. **Restart Preflight** opens the new version. Nothing installs by itself, and not while you're live or testing.
- **Checked before anything changes.** The signature (either of the maintainer's two keys), that it was signed for this version, the checksum, and the new version's own self-test on your PC. If one fails, the version you have stays and Preflight says why.
- **Each release has a pacman package,** `stream-preflight-bin.pkg.tar.zst`. The release workflow installs and runs it before publishing.
- **An update you haven't installed stays visible.** The notice used to vanish until the next day if you closed and reopened Preflight.
- **From beta.23 or older:** those versions can't do this yet, so install beta.24 once by hand (see the README). After that, use the button.
- The README no longer sends you to the AUR, where the packages aren't published.

## v0.1.0-beta.23

A calmer flow, from an approved mockup. Nothing about the test or how fixes are found has changed.

**The first time**

- The Deck shows only **Get started** until OBS has connected once and you've said how you stream. You choose right there instead of on another page, and the one big button goes to the first test. No score, tiles or fixes before there's a test to base them on.

**Fixes**

- The headline is the change itself: "Lower your bitrate to 4500 kbps". Bitrate fixes also show the number now and the number to change to.
- **This round** beside it lists every fix in order. Click one to open it.
- The reason is one line. What you get, the trade-off and other ways are under **Why**.
- **Skip for now** is **Later**. **Keep as is** is **Don't suggest again**, and Details lists those under **Not suggested again**, where you can bring them back. On "Before you go live", the same button is **Don't check again**.
- The scores and the row of readings are no longer repeated here. They're in Details.
- The Deck's **Fix next** uses the same names as Fixes.

**Live, when you're not streaming**

- Says whether you're ready and why, with one button to what's left, and shows your last stream. It always agrees with the Deck.

**Test**

- The "First time" tip is gone: it said the same as the steps under it. The steps now say to get into real play, and use the names on OBS's buttons.

**Corrected**

- The Deck said **Ready to go live** from OBS's settings alone, before any test. It now says your settings look good and offers the test.
- Opening an optional fix from the list no longer shows the "optional ones next" page first.
- **Last stream** says which lost frames were your internet and which were your PC.

## v0.1.0-beta.22

Corrections from a walk through the whole app as a new and a returning user.

**Every page gives the same answer**

- **One verdict per test.** Test could say "Viewers would notice problems" while the Deck said "mostly ran smoothly". Both use the same words now, and the line under Test's headline is the first item in Fixes.
- **Never "Good" with something important left to fix.** The Deck's ring and **Your settings** turn amber and say **Almost**. The PC tile says **Check** when there's little headroom.
- **One bitrate.** When your last stream dropped frames, Fixes says to lower the bitrate, and Details and History give the same number: the lowest that fits your platform, your upload and that stream. It goes away after a stream without dropped frames. History says **Done** once you've lowered it.
- **Your games** on Details says **see Fixes** instead of "not OBS" when only one game is tested.

**Flow**

- After a test with something to fix, the main button is **See the fixes**; **Test again** is a link.
- The Deck says how long the next test is. A first test is 1 minute, but it promised 2. **Check with a 1-minute test** now runs that one.

**Looks**

- Headings use the bundled title font. It was asked for by the wrong name, so a system font was used. The window check fails if a bundled font is missing.
- Checkboxes and radio buttons are drawn in the app's own colours.
- Pages are up to 1200 wide and centred in bigger windows, and the top bar lines up with them.
- Details: text no longer runs out of the **Your games** card. History: labels don't cover card names, and the dots line up.
- The rail's tooltips open beside it instead of over the next button.
- Settings › General no longer has the note about things that moved to Details.

## v0.1.0-beta.21

Only a removal: code that was there for old versions. If you've used beta.9 or newer, nothing changes.

- **Settings from beta.8 and older aren't moved any more.** Those versions kept them in `~/.config/streampreflight` and `~/.local/share/streampreflight`. Nothing is deleted; the [FAQ](docs/FAQ.md) says how to bring them along by hand.
- **Preflight no longer looks for a copy in `~/.local/bin`** (the one-line installer of beta.14 and older). **Start at login** and the app menu use the copy you're running.
- `stream-preflight --uninstall` still removes a copy pacman didn't install, but not the links older versions left behind.

## v0.1.0-beta.20

A tidy-up of the code, and one bug it uncovered. Every page's data was compared with beta.19's and is otherwise the same.

- **Fix:** after a test, the Deck could never say **Ready to go live**, and **Before you go live** stayed even with everything ticked (since beta.17).
- **One file per page** in `src/appcore/`: `deck.rs`, `test.rs`, `fixes.rs`, `live.rs`, `history_page.rs`, `details.rs`, `settings.rs`, `help.rs`, `get_started.rs`, `dialogs.rs` and `report_box.rs`. Background work is in `jobs.rs`, each game's saved results in `games_shown.rs`. `snap2.rs`, `home.rs`, `results.rs`, `setup.rs` and `preflight.rs` are gone.
- **`src/games.rs` is now `src/games/`:** `paths`, `parse`, `rules`, `scan` and `tests`.
- **Pages are named in the code as the window names them** (Deck, Details, History, Live, Get started), and steps have names instead of numbers.
- **Not worked out any more:** fields no page showed, including the rest of the old Ready page.
- **Shared pieces:** the row divider and the pulsing dot are one component each, and plurals come from one helper.

## v0.1.0-beta.19

Bug reports that show what really happened, and fixes for numbers and words that didn't line up.

**Bug reports** (Help › Report a problem, or `stream-preflight --report`)

- **Warnings and errors** come first, each listed once with how often and when, from this session, the one before and the tray.
- **The window's own errors are recorded.** Messages from Qt and the pages used to go only to the terminal.
- **What you did**: the last 80 clicks and page changes, and what Preflight did by itself (moved to the next fix, showed or cleared the problem line). Typed text, passwords, paths and addresses are never kept, only the button's name.
- **Crashes inside Qt or a driver** now leave a crash note saying where. Before, only crashes in Preflight's own code did.
- **The session before** is included (people often restart before reporting), and the tray-only log.
- **Preflight checking itself**: text and numbers on screen that can't be right, measurements that can't be right, whether the fix counts agree, slow moments, and Preflight's own processor and memory use.
- **What was on screen** covers the current layout: page, problem line, the Deck's score and button, the go-live checks and your place in Fixes.
- **Versions** of Qt, Kirigami, Plasma, OBS, PipeWire and the graphics driver, plus screens and scaling. More preferences too.
- **Fix:** what Preflight read from OBS and your games was never written to the log, so no report had it.

**Fixes**

- Closing or opening OBS is noticed on every page. On the Deck, Details, History and Settings the top bar could keep saying "OBS connected" after OBS closed.
- A bitrate above your platform's limit is listed in Fixes even when the upload test is off or failed. Details already said "too high" while Fixes stayed quiet.
- The Fixes counter ("1 of 3") follows your place in the list. It could jump when OBS closed or a new problem appeared.
- Details' headline adds up to its "All" tab: optional, kept and unchecked settings are counted.
- Two PCs: the other PC's fixes show again, on Fixes and Details (missing since beta.15).
- "Preflight can't reach OBS" no longer flashes while it starts.
- Page names match everywhere: Settings › About, OBS & PCs, Notifications & tray, Privacy & data. **Report a problem** has one name.
- "1 frames", "1 settings" and "1 seconds" can't appear.

**For developers**

- `scripts/check.sh`'s window check also fails when text or numbers on any page look wrong.
- New tests for the Fixes counter, when a round of fixes ends, report privacy, and the self-checks.

## v0.1.0-beta.18

Stream Preflight is now made for **CachyOS only**. This is a removal and nothing else: the app, its checks and its words are the same as in beta.17.

- **Removed: the Windows version.** The old Windows window (egui) and every piece of Windows-only code are gone: the self-updater, the installer and Start menu entry, the Windows tray, PresentMon frame-rate reading, Windows GPU and display readings, the Windows password encryption, the icon font and the `.ico` icon. The Windows dependencies (eframe, windows, winreg) are gone from `Cargo.toml`, along with `flate2`.
- **Advice is CachyOS advice only.** Fixes that had a Windows version (driver control-panel frame caps, Display Capture, Windows encoders) now only show the Linux steps they already showed on CachyOS.
- **Docs** say CachyOS throughout, and explain how to install with `makepkg` from the repository until the AUR package is published.
- Proton and Wine games are unchanged: Preflight still reads their Windows-style paths and `.exe` names inside the Proton prefix.

## v0.1.0-beta.17

A simpler layout, from the mockup approved for 1.0: fewer pages, one main button on each, and less to read. The checks, the tests and the advice are the same as in beta.16; only where things are and how you move between them has changed. Preflight is still read-only.

- **Five pages on the rail:** Deck, Test, Fixes, Live and History (Alt+1 to Alt+5). **Setup is now Details** (Alt+6, or the Details link on the Deck). The Next bar at the bottom is gone; each page has its own one main button.
- **The Deck ends Fixes.** The Ready page is gone. When nothing important is left, the Deck says so, its button turns quiet (**Check with a short test**) and a **Before you go live** card holds the last checks that used to be on Ready (mic muted, game audio, capture, webcam, other recorders, Do Not Disturb, title and bandwidth). **Changed today** lists what you changed in the last day.
- **Fixes moves on by itself.** When Preflight sees the change in OBS, it says so and opens the next fix after a moment (**Next fix now** skips the wait). A pulsing **Watching OBS** line replaces **I changed it** for OBS settings; **I changed it** stays for game and PC settings Preflight can't see. After the last fix, Fixes returns to the Deck.
- **Get started has two steps:** Connect OBS and How you stream. Games are found by themselves, and the Deck's button runs the first test.
- **Test start is shorter:** Remember my choice, Quick check, Notify and Sound fold into one **Options** line that says how they're set.
- **The test result is short:** the verdict, one line for each thing that affected the test, and links: every number (in Details), what viewers saw, and the test recording.
- **Details** (was Your setup): every setting in one list you can search, filtered **All / To look at / Kept**. Beside it: where Preflight looked for each game, saved setups, what you chose to keep, the last test's numbers and your settings before Preflight.
- **History** is a list of streams and tests (All / Streams / Tests) on the left; click a stream to see it on the right.
- **Live** opens with one line that says how it's going and whose problem it is: your upload or your PC. The tiles say **Dropped (your internet)** and **Skipped (your PC)**.
- **Settings has six tabs:** General, Look, OBS & PCs, Notifications & tray, Privacy & data, and About (updates, self-test, logs). Help links to the folder list in Privacy & data.
- **One problem line.** When OBS can't be reached (or needs its password), or a test is waiting for OBS to record, one sentence and one button appear in the same place on every page.
- **A quieter top bar:** OBS and your game. How you stream is in Settings › General; to change it for one game, click the game in the top bar.
- **Tray and notifications use the same words:** "Ready to go live", "Watching OBS", "viewers see stutter", "Your upload is struggling, not your PC". The update notice says to update with your AUR helper.
- **Fix:** losing OBS while on Fixes no longer counts as a fix made.

## v0.1.0-beta.16

A cleanup: nothing you see or do has changed since beta.15. It's kept apart from new features so a problem can be traced to one or the other.

- **The window redraws less.** Rust sends the window three parts (the top bar, the page, the pop-ups), each only when it changes. During a test the countdown updates the page every second; the rest of the window no longer redraws with it.
- **Easier-to-read code.** The checks (`analysis`, about 6,300 lines) and the game-settings reader (`autoread`, about 3,000) are each split into files by topic. The code moved unchanged.
- **Shorter QML.** About 180 null checks in the window's QML use optional chaining (`a?.b ?? ""`) instead of longer guards, with the same results.
- **Less code in the Linux build.** The self-updater's download, swap and roll-back code is now built only for Windows; Linux updates come from the AUR. The menu-entry writer that only the old one-line installer used is gone.
- **Docs.** README no longer says the update check verifies signatures itself: it lists only releases that publish a signature, and the `-bin` AUR package verifies it before installing.

## v0.1.0-beta.15

The new Linux window: Kirigami (Qt 6 and QML) in place of the old one, so it can be tested before 1.0. The tests, the measuring, the OBS connection and every check are the same Rust code as before; only the window is new. Linux installs and updates now come only from the AUR.

- **A native KDE window.** Preflight's window is now Kirigami, KDE's own toolkit, on Qt 6. It follows your desktop's scaling, fonts and accessibility settings, and with `qqc2-desktop-style` installed its checkboxes, switches, menus and text boxes look like the rest of Plasma. The flight-deck colours, the rail, the Deck, the test screens, Fixes, Live, History, Setup, Settings, Help and the pop-ups are all redone in it, with the same content and the same buttons.
- **The same screens, a few things easier.** The viewer preview opens in a pop-up with your recording and what viewers got side by side (Earlier, Later, Zoom to actual size). Command search (Ctrl+K) matches the words you type in any order. The readings strip sits above Fixes, Ready and Your setup. Hovering a word under a fix's "Why?" explains it.
- **Install and update from the AUR only.** `stream-preflight-bin` (the signed build, checked against the maintainer's keys before it installs) or `stream-preflight` (built from source). The one-line installer and the self-updater are gone on Linux: `--update`, `--rollback` and `--install` now say to use the AUR, and Settings › Updates & about tells you when a new version is out so your AUR helper can install it. **If you installed beta.14 or earlier with the one-line command,** run `stream-preflight --uninstall` (your settings and history stay), then install `stream-preflight-bin` from the AUR. Beta.14's own updater won't offer this version, because it needs Qt.
- **New dependencies.** Qt 6 (`qt6-base`, `qt6-declarative`) and `kirigami`; the AUR packages pull them in. `qqc2-desktop-style` is optional, for KDE's look.
- **Checks.** `scripts/check.sh` now also opens every page, settings tab and pop-up offscreen and fails on any QML problem. CI and releases run in an Arch Linux container, with Arch's own Qt and Kirigami.
- **Release files.** A release now has `stream-preflight-arch.gz` (what `stream-preflight-bin` installs), `SHA256SUMS` and its signature, `SHA256SUMS.minisig`. There's no `stream-preflight-linux.gz` or `install.sh` any more.
- **Windows** keeps the previous window for now; nothing about it changed.

## v0.1.0-beta.14

The 1.0 candidate: everything planned for 1.0, so it can all be tested. A new flight-deck look, a choice of test, a list of what else is running, and results that explain what caused a problem. Preflight is still read-only: it never changes OBS or your game, and never controls OBS.

- **A new look.** The sidebar is a narrow rail of icons with their names under them: Deck, Test, Fixes, Live, History and Setup (Alt+1 to Alt+6). The top bar has the app's name, pill-shaped chips, and a magnifier for command search (Ctrl+K).
- **The Deck.** Home leads with one score in a ring (the weaker of how smoothly the last test ran and how good your settings are, with both on hover), the headline and one glowing button. Under it, four instruments: Game, OBS, PC and Network, each with Good or Check; click one for Setup. Then **Fix next** (the top three fixes, where to change them, what you get) and **Last stream** (the bitrate line and dropped frames). The Next bar is left out here, because the card already says what to do.
- **Pick your test.** **Record only** is private and checks your game, encoder and PC. **Stream and record** also tests your upload and dropped frames, hidden from viewers with Twitch's bandwidth test (Preflight shows where to add it and reminds you to take it off) or a YouTube unlisted stream. **Remember my choice**, **Quick check (1 minute)** and the notification options sit with the choice.
- **Also running.** Before a test, Preflight lists the programs that can affect a stream, with what each one means: game stores downloading (Steam, Heroic, Lutris), cloud sync and torrents uploading, music players and browsers playing sound that Desktop Audio picks up, voice chat, system updates and other recorders on the GPU encoder. Program names only, never window titles; for sound, only which program is playing, never what.
- **Results that explain causes.** During the test Preflight notes the PC's network use and OBS's upload every 5 seconds. Afterwards, **What else affected the test** says, for example, "Steam's download caused your dropped frames" (only when the frames dropped while the PC was downloading), "Nothing else on this PC caused the dropped frames" (then it's the connection or the route), "Spotify was in your stream", "Discord also used the GPU encoder", or which programs made no difference, each with its fix. The main button can be **Test again with Steam paused**.
- **The test screens, redone.** While measuring: a big countdown, four live readings with a word each (GPU, Encoder, Skipped frames, Game audio), **Hide to tray (keeps measuring)** and a checklist that ticks itself. After: one plain verdict ("Your PC is ready. Two things around it aren't."), chips for the test type, length and what was open, and **Upload during the test** for stream-and-record tests.
- **Live, redone.** A LIVE pill with the clock, one amber message that says whether a problem is your upload or your PC, the bitrate with Steady or Unsteady, **Where it's going** (each stream and the recording with Good or Check), and dropped, skipped, GPU and encoder numbers.
- **Advice checked against today's platform guidance** (December 2026): YouTube 1080p60 is now about 17000 kbps with H.264 or 12000 with AV1 or HEVC (1440p60: 34000 or 24000). Twitch stays at 6000 kbps and Kick at 8000. A 44.1 kHz sample rate, which YouTube recommends, is no longer flagged.
- **AUR packages.** `stream-preflight-bin` (the signed release, checked against the maintainer's keys before it installs) and `stream-preflight` (built from source). Installed in `/usr`, Preflight doesn't add a second menu entry, doesn't update itself and points uninstalling to pacman. `scripts/aur-update.sh` updates both PKGBUILDs after a release, and `scripts/check.sh` checks them.
- **Bug reports from the command line** (`stream-preflight --report`) include your newest test and the last log lines, with the same things removed as always.
- **Keyboard and screen readers.** Rail items say which page is open; test choices are radio buttons; checklist lines read "…, done" or "…, waiting"; tiles read their label, value and state; the score ring reads "85 of 100, Ready". Everything is reachable with Tab and Space.
- **Tests for every rule.** Each fix rule has a test that it fires when it should and stays quiet when it shouldn't, every rule has a plain heading, and every fix says where to change it.
- **Docs.** [PRIVACY.md](PRIVACY.md), [docs/FAQ.md](docs/FAQ.md), a test checklist ([docs/TESTING.md](docs/TESTING.md)) and a tester brief ([docs/TESTER-BRIEF.md](docs/TESTER-BRIEF.md)).

## v0.1.0-beta.13

The UX pass: easier to connect, scores and fixes in plain words, word from Preflight while you're in the game, a simpler layout, and the payoff after a retest. Preflight is still read-only: it never changes OBS or your game.

- **Connect OBS, step by step.** Get started › Connect OBS shows three steps, each with a simple drawing of OBS's own window and the thing to click outlined: Tools › WebSocket Server Settings, Enable WebSocket server, then Show Connect Info › Copy. There's a Paste button, and the password is checked a moment after you paste or type it, with no Connect button. Settings › OBS & PCs uses the same box.
- **It says why it can't connect, in one line.** Checking, OBS isn't open (Preflight connects by itself when it opens), the WebSocket server is off, OBS needs its password, that password didn't work (with Paste again), or connected. "Isn't open" and "server off" are told apart by whether OBS is running.
- **Scores in words.** Each dial has a word under it: Great (90+), Good (75+), Needs work (50+) or Rough. The dials are called "How smooth it ran" and "Your settings", and hovering says what good looks like. Score colours follow the same steps (green from 75, amber from 50), everywhere.
- **Fixes in plain words.** Each fix's heading says what it gets you ("Stop the stutter viewers can see"), with the change itself under it. Each setting has a one-sentence explanation of what it is, and "You can set it back to … any time". Help has a new "Words explained" list.
- **Show me where.** Each OBS setting has a "Show me where" drawing of OBS's Settings window, with the section and the setting outlined. (Drawn by Preflight, not screenshots.)
- **A quick first test.** A new user's first test is the 1-minute one. "Notify me when it's done" and "Play a sound too" sit right on the Test page. When the bar fills, a desktop notification says "Test done · stop recording", so you know without leaving the game.
- **Notifications work without a tray.** They're desktop notifications, sent when Preflight isn't the window in front, on any desktop. The optional sound is the desktop's own "complete" sound.
- **Alerts while live.** When frames start dropping (0.5% or more) or it gets rough (2%), a notification says what's happening and what helps, at most every 5 minutes, never during a test stream. The tray icon's dot turns amber or red while it lasts. You can turn this off in Settings › Notifications & tray.
- **Your setup is in the sidebar** (Alt+6). **History is one page**: the last stream at the top, then every test and change. **Settings has five sections**: General (with Appearance), OBS & PCs, Notifications & tray, Privacy, and Updates & about (with Advanced and uninstall).
- **The payoff after a retest.** Every retest of the same game is compared with the one before, not only "Check my changes". Home shows "Your changes worked" with "How smooth it ran 64 → 82" (or says honestly that it ran less smoothly). Once you've made fixes, the Test page's Next step is "Check my changes".
- **More at home on KDE.** Dialog and menu corners closer to Breeze, a thicker focus ring on text boxes, tighter menus, and tooltips that appear a little sooner.

## v0.1.0-beta.12

A polish pass: fewer empty boxes, fewer words, each count said once, and real buttons instead of underlined links. Plus a few behaviour fixes.

- **Test, before a test**: no empty readings strip and no "Not tested" dials until there's something measured. The steps are one line each ("OBS is connected", "Start your game", "Press Record in OBS"), without numbers. "Change", "Stop the test" and "Test without OBS" are buttons. The finished test says "Cyberpunk 2077 · 2m 30s" or "No game running · 2m 30s".
- **Readings strip**: readings that can't be read (or a stream that isn't live) are left out instead of showing "–", and amber, red and green readings colour the number as well as the sparkline.
- **Fixes**: Keep as is, Skip for now and This looks wrong are buttons. "Spotted it" names the first change and puts the rest under "Show all". The page heading no longer repeats the count; it says "Fixes · 1 of 6 (4 optional)", so it squares with the sidebar badge.
- **Home**: the headline says how many things to fix, once; the optional ones are mentioned in the line below. The card's main button is left out when the Next bar already has it, so each screen has one main button. The Next button says "See the fixes" instead of repeating the count. Words like "On" use the text font, not the number font.
- **Live**: dropped and skipped numbers take their level colour; GPU and encoder rows are left out when they can't be read; the idle page says it in one line.
- **Your last test stays after a restart**, including one run with no game open (kept until the next test). Before, Home said "no test yet" after every restart.
- **The test-recording reminder comes at most once a day**, even if you just close it ("Remind me later" is now "Remind me tomorrow"). It's a proper dialog: Escape closes it.
- **What's new** is a proper dialog too, without the resize grip.
- **Settings**: the sections are a list down the left, so they never wrap in a narrow window. "Style for new games" uses the same tiles as Get started. Without a tray, the Tray section is one line instead of a card of greyed-out options. The upload test setting says "at most every 6 hours" instead of "each time".
- **One sidebar**: the folded icon rail and Ctrl+B are gone. In a window narrower than 1100 px, the sidebar drops its second lines instead. It says "What to fix" under Fixes, and hovering a page shows its Alt shortcut.
- **The stream summary** no longer tells you to use your GPU encoder when the stream already used one (the same fix Fixes got in beta.11).
- **Small actions are quiet buttons everywhere** ("Dismiss", "Don't suggest this again", "Check my changes", "Keep it"), and links are kept for going to another page. During a test, GPU and temperature boxes only show when this PC can report them, and a single reading in the strip stays tile-sized.
- **The game chip** only shows a dropdown when there's another game to pick.
- **History**: "More history" is three folded sections (upload speed by time of day, original game settings, saved setups); the readiness chart is gone.
- **Logs**: an offline PC logs "speed-test server unreachable" as a warning once a day, not at every start.
- **Settings format 4** removes the `previous.log` files early betas left behind.
- **Wording**: the tour says "what to fix" like everywhere else.
- **Docs**: README screenshots of Home, Test, Fixes and Live.

## v0.1.0-beta.11

Fixes from going through beta.10 again, Preflight doing less work in the background while you play, and old leftovers removed. No new features.

- **The upload speed test runs at start-up for everyone.** Since beta.5 it waited for the old welcome screen to be finished, so newer installs only got it from Re-check.
- **Fixes only suggests the GPU encoder when OBS isn't already using one.** With NVENC, AMF, Quick Sync or VA-API it suggests a faster preset instead.
- **Skipped frames show during a recording test**, worked out from OBS's counts since measuring began, instead of staying "–" until the end.
- **Settings show what will really happen**: without a tray, the tray options are greyed and show "Quits Preflight" and "Open the Live page"; "Start in the tray" is unticked while Start at login is off, and "Background grid" while Reduce motion is on. Hovering says why.
- **Privacy › Storage counts only log files** (the app's own marker files were counted too), and says the tray keeps its own 3 logs.
- **Small fixes**: Live and the stream summary leave out outputs that sent no frames (such as an idle replay buffer); dropped and skipped frames are green under 0.5%, amber under 2% and red above, everywhere; counts say "to fix" everywhere, and a fix Preflight saw you make no longer counts in the sidebar badge, Home and the tray while Fixes had already stopped counting it; the Last test numbers on Home no longer push the card past the window edge; Help has the same heading as the other pages; the Next bar's "NEXT" lines up with its sentence in a small window.
- **The encoder check is much lighter**: it runs on one thread that keeps NVIDIA's library open, and looks up only the programs using the encoder instead of reading every process every 5 seconds.
- **The OBS and game check is lighter**: it runs on one thread that keeps its process list, so only new programs are read in full, and it no longer measures CPU and memory it doesn't use. Saved results are re-read from disk only when they change.
- **The Test page doesn't redraw while it waits** for you to press Record (the "watching" ring is still), and checks OBS once a second instead of twice.
- **Past streams**: the newest 200 stream summaries are kept and older ones are deleted. Summaries are worked out once instead of on every frame, and only the 20 you can open in History keep their full detail in memory.
- **Less work while drawing**: notices wake the window once, when they end, not 4 times a second; the OBS connection sleeps until its next check instead of waking twice a second; Privacy reads folder sizes every 5 seconds instead of every frame; the game menu no longer checks files on every frame.
- **Smaller program**: egui's own fonts are no longer built in (Inter, JetBrains Mono and Space Grotesk cover everything shown), and the icon font has only the 10 icons in use. The upload test uses a 1 MB block of random data, repeated, instead of 4 MB.
- **No glow in the background**: the faint lime glow at the top right is gone; the house standard keeps glow for the main button.
- **Removed**: the `download/` folder and `scripts/make-download.sh` (versions up to beta.7 can't update themselves any more: reinstall them with the one-line command); the installer's fallback to it; the welcome screen's first page and step numbers (Get started on Home has its two pages); clean-up of the old "Stream Pre-Flight Check" name; the old `previous.log` clean-up; unused settings fields, functions and 38 icons; the "Streamlabs and Meld coming in a later build" note; the build label next to the version.
- **Settings format 3**: the welcome screen's "done" flag becomes the Get started tick, and the clean-up of programs that aren't games runs once instead of at every start.
- **Docs**: the bug report form points to Help › Report a problem › Save to file; new screenshots.

## v0.1.0-beta.10

A round of fixes: 51 bugs found by going through every screen, button and message in beta.9. No new features.

- **The tour now appears on new installs.** It was waiting for a setup step that no longer exists.
- **No false "closed unexpectedly" notice.** Logging out, shutting down or `kill` now count as a normal close.
- **Dialogs are real dialogs.** Report a problem, Update and Uninstall dim the window behind them; nothing behind reacts, Escape closes them, and they scroll instead of growing taller than the window.
- **The "test recording is still saved" reminder waits** until you're not live, not testing and no other dialog is open.
- **Command line**: `--help` lists the options; an unknown option is an error (exit code 2) instead of opening the window; `--uninstall` asks first (`--yes` skips the question); the exit code is 1 when the window can't open; a full `--self-test` no longer fails just because OBS is closed.
- **Reports hide more, and garble less**: version numbers after a program name ("obs 31.0.2.1") stay; email addresses become `<email>`; user names with a space are removed whole; a home folder inside a longer name is no longer cut in half; a PC named like the distro (for example "cachyos") no longer turns "CachyOS" into `<host>`; code paths like `a::b` and ratios are no longer taken for IPv6 addresses; `aabb.ccdd.eeff` MAC addresses are removed.
- **DNS fallback has a switch and is in the privacy notes**: **Settings › Updates › If this PC can't find GitHub, ask a public DNS service**.
- **The numbers agree**: Home, the sidebar badge and Fixes show the same "to fix" count, with optional ones named separately; the Setup score is blank until OBS has been read; a stream under a minute shows seconds instead of "0 min"; History no longer says "Nothing to change" above a tile that shows lost frames; Live says "not readable" instead of "has room" or "busy" when there's no reading; the OBS line no longer has a stray comma.
- **The Test page says where it is**: "Test in progress", then "Test complete", and it says when no game was running.
- **Wording brought up to date**: the tray icon turns lime when live (not red); "stream summary" instead of "post-flight"; logs are "1 MB per file, the last 3 kept"; status words in History are Good / Check / Fix.
- **What's new is in plain words** and opens once by itself after an update. Help no longer carries years of old release notes.
- **Layout**: cards no longer run under the scrollbar; Undo and other notices sit above the Next bar; small buttons ("Suggest again", "Open", "Close") are full height; the Next bar's sentence shortens instead of running under its button; in a narrow window "Not live" becomes a dot instead of overlapping the chips; the style menu's text is no longer stretched; the Last stream numbers on Home no longer touch.
- **Top bar and sidebar**: chips that jump to a page no longer show a menu arrow; the setup screen has Help and Settings top right too; Settings and Help are top right only (Help is the first item in the ? menu), not also in the sidebar.
- **Settings**: Advanced now has the self-test, "Record more detail" and the reports folder (moved from Help), with Install; "Background grid" is greyed while Reduce motion is on; "Minimize to tray" says "Minimize" on a desktop without a tray.
- **Report a problem**: the saved path wraps and can be selected; all buttons sit in one row.
- **Lighter when idle**: Fixes redraws every 5 seconds instead of every second, and Help every 15 instead of every 3.
- **Tray**: the icon now changes on time when the window is hidden, and in tray-only mode (where the 400 ms hold could stop it changing at all).
- **Undo isn't cut short** by another notice arriving, and helper programs (file manager, text editor) no longer leave a finished process behind.
- **`download/` stays at beta.8**, frozen through this release; it's deleted in the next one.

## v0.1.0-beta.9

The family look and flow: a light theme, the same layout and dialogs as the other apps, and safer settings, logs and reports. First version that only installs signed updates.

- **Light and dark themes**: follows your desktop by default, or pick Dark or Light in **Settings › Appearance**. The navy "hull" colours shared by the family (house colour update v1.3), lime text and links (#3F6212 in the light theme), and the same green, amber and red for good, check and fix everywhere. Every colour comes from one place, and a test checks that all text is readable (4.5:1) on every background in both themes; `--self-test` checks it too.
- **Calmer effects**: the purple glow is gone and only the main button glows (a soft 12 px lime glow). Corner brackets mark only the active card; other cards get a thin lime edge. The background grid can be turned off, and **Reduce motion** turns off animations.
- **Built-in fonts and icons**: Inter for text, JetBrains Mono for numbers and logs, Space Grotesk for titles, and Lucide icons, all inside the program, so text looks the same on every PC. Text sizes are 12 / 14 / 16 / 22. Licences are in `assets/fonts`.
- **New app icon and tray states**: the launcher icon is the lime symbol on #0C1016. The tray icon is grey when OBS isn't connected, plain when ready, lime while testing or live, with an amber dot when something needs you and a red dot when something is wrong. It waits 400 ms before changing, so it doesn't flicker.
- **Help menu, top right**: Report a problem, What's new, Keyboard shortcuts, Show the tour and About, next to the Settings gear and an Update button when there's an update.
- **Update dialog**: "Stream Preflight X is available" with the release notes, **Update now**, **Later** and **Skip this version**, then "Update installed. Restart to use it." Preflight no longer restarts by itself. **Settings › Updates** has a Stable / Beta switch and says when it last checked.
- **Report a problem**: a short summary, "What happened, and what did you expect?", and a preview of exactly what's included. **Save to file**, **Copy report**, **Open log folder**, and **Open on GitHub**, which warns that it creates a public issue and fills in only the summary and the app and system lines. The report starts with app, version, channel, install type, distro, desktop, Wayland/X11 and kernel.
- **Settings in the family order**: General, Appearance, Updates, Privacy, OBS & PCs, Tray & notifications, Advanced, About & uninstall, with the red Uninstall box last. Uninstalling now keeps your settings and logs unless you tick **Also delete my settings and logs**, and ends with "Stream Preflight is uninstalled. Thanks for trying it."
- **Keyboard**: Ctrl+K searches pages and commands, Ctrl+, opens Settings, ? shows all shortcuts, Ctrl+Q quits.
- **A short tour** for new installs (5 steps, skippable). After an update it's offered in What's new instead.
- **Undo**: clearing history, forgetting the OBS password, unpairing and deleting a test recording all offer **Undo** for 10 seconds before anything is removed for good.
- **"Closed unexpectedly" notice**: if Preflight didn't close normally last time, it says so at the next start, with **Report** and **Dismiss**. Crash files from the last 10 sessions are kept.
- **Safer settings**: saved through a temporary file and a rename, with a rolling backup at most every 15 minutes (5 kept). A broken settings file is replaced by the newest good backup instead of starting fresh. History and other data files are saved the same way.
- **New folders on Linux**: `~/.config/stream-preflight` (settings), `~/.local/share/stream-preflight` (history and data) and `~/.local/state/stream-preflight` (logs), moved automatically from the old folders. The old folder names become links to the new ones, so going back to an older version still finds everything.
- **Logs**: up to 1 MB per file, 3 files kept, plus the last 500 lines in memory for reports.
- **Reports remove more**: the same placeholders as the other apps: `~`, `<user>`, `<host>`, `<ip>` (IPv4 and IPv6), `<mac>`, `<secret>` and `<steamid>`, including Windows-style paths like `Z:\home\name`. Version numbers such as 0.11.0.1 are no longer mistaken for addresses.
- **Updates when DNS fails**: if your PC's own DNS can't find GitHub, the updater asks a public DNS service (Cloudflare, then Google) over HTTPS. The connection to GitHub is still checked as usual.
- **Signed updates only**: from this version on, an update installs only with a valid signature from the maintainer's main or backup key.
- **`download/` stays at beta.8**: it's no longer updated. It stays frozen through this release and the next, then it's deleted.

## v0.1.0-beta.8

Safer updates: signed GitHub Releases, a self-test before every swap, and a way to go back. Plus three fixes from the latest bug report.

- **Signed releases**: each release is built by GitHub Actions from its tag, as a draft first. `SHA256SUMS` is signed with minisign and checked against both public keys before the release is published. The app installs an update only when the download matches `SHA256SUMS` and the signature comes from the main or the backup key; a release without its signature yet counts as "not ready yet". This version is installed by the old updater; from here on, signatures are required.
- **Self-test before every swap**: an update is put next to the program, must pass `--self-test --quick`, and only then replaces it.
- **Go back**: the version you had is kept. **Settings › Updates & about › Go back to vX**, or `stream-preflight --rollback`. Installs in `/usr` or `/opt` point you to your package manager instead.
- **One window at a time**: opening Preflight again brings the open window to the front, instead of starting a second copy. Updates, the tray hand-over and the installer still restart it cleanly.
- **Command line**: `--version`, `--self-test [--quick]`, `--report`, `--update`, `--rollback` and `--uninstall [--delete-settings]`.
- **Installer options**: `--beta`, `--version X`, `--no-launch`, `--from-source` and `--uninstall`. It reads GitHub Releases, checks the checksum, and checks the signature when minisign is installed. While there's no signed release yet, it falls back to the `download/` folder.
- **Upload test reused for 6 hours**, kept across restarts, so a quick re-check doesn't use data every time. The Network card says how old the result is.
- **Game audio shows Unknown** when OBS isn't connected, instead of "None" marked Good.
- **One wording for the NVENC preset** in the Setup table and the fleet line: "P6 or P7", "P6 or P7 (P5 for <busy game>)", or "P5" when every tested game keeps the GPU busy.
- **Licence**: GPL-3.0-or-later, with SPDX headers in every source file and a dependency licence check (`cargo deny check licenses`) in `scripts/check.sh`. `check.sh` also runs the program's quick self-test and checks the issue templates.
- **Repository docs**: CONTRIBUTING, SUPPORT, SECURITY and RELEASING, plus a bug report form and a pull request checklist.
- **Last version in `download/`**: beta.8 is placed there one last time, so beta.4 to beta.7 can update to it. `download/` then stays frozen and will be deleted after two more releases.

## v0.1.0-beta.7

The first clippy cleanup and a single check script, on their own so anything they break is easy to trace. Nothing looks or works differently.

- **Clippy now passes with warnings as errors**: 157 warnings fixed, mostly nested `if`s joined into one, plus type names for long tuple types and a few small tidy-ups. Each fix keeps the same behaviour; every screen was compared pixel by pixel against beta.6.
- **One check script, `scripts/check.sh`**: formatting, clippy, build, tests, shell scripts (`sh -n`/`bash -n` and shellcheck at default severity) and workflow files, in that order. CI runs only this script, so a local pass means a CI pass. It checks for every tool first and lists any missing ones with the Arch command (`sudo pacman -S --needed …`); exit code 0 = passed, 1 = a check failed, 3 = only tools missing. A shellcheck version other than CI's still runs, with a note.
- **Pinned tools**: Rust 1.97.0 in `rust-toolchain.toml`, shellcheck 0.11.0 and PyYAML 6.0.3 in CI, so a new tool release can't break CI overnight.
- **CI steps say what they run**, and use the current major versions of GitHub's actions.

## v0.1.0-beta.6

A behind-the-scenes release: the code is reorganised so the next updates are safer to make. Nothing looks or works differently.

- **The window code is split by screen**: the 8,200-line `app.rs` is now `src/app/` with one file per screen (Home, Test, Fixes, Your setup, Live, History, Settings, Help) plus shared state, the frame around every screen, the tray, two-PC support and small drawing helpers. This makes each screen easier to change without touching the others.
- **The code is formatted with `cargo fmt`**, ready for the formatting check that CI gains in the next release.
- **Checked unchanged**: every screen was compared pixel by pixel against beta.5 (only the clock differed), and all 75 tests pass.

## v0.1.0-beta.5

**Easier to find your way**
- Opens on **Home**. No forced welcome: a **Get started** card (how you stream, connect OBS, start your game, first test) you can do in any order, tick off by itself, or hide.
- Home leads with one plain answer, then your top fixes, last test and last stream.
- A simpler sidebar: **Home, Test, Fixes, Live, History**, plus Settings and Help. Alt+1 to Alt+5 jump between them; Ctrl+B folds it.
- A **top bar** for OBS, your game, style and platforms, each one click from changing, and whether you're live.
- Nothing is locked: pages that need OBS show a note with a Connect OBS button.

**Lighter while you game (same look)**
- No redrawing while minimized or in the tray; at most once a second while another window is in front. Animations step once a second.
- The background is built once and reused. Game settings files are only re-read when something changed. Game profiles are loaded once.
- Help shows Preflight's own processor and memory use; stream summaries record memory at the start and end.

**Recording while streaming**
- The Live page asks OBS every 5 seconds whether it's recording (this fixes Hybrid MOV and MP4 recordings showing as "Not recording"), with the recording's timer and rate.
- The Live page's encoder and "Each output" numbers now come live from OBS, not from before the stream.
- The stream summary says whether you recorded, for how long and at what rate; Recording space uses that real rate.
- Your setup shows OBS's "Automatically record when streaming" setting.

**Tray and startup**
- Start at login (off by default) and start in the tray. When you go live: stay in the tray, or open the Live page.
- The tray icon shows OBS not connected, ready, things to fix, testing or live.
- On KDE/GNOME Wayland, going to the tray closes the window and a small tray-only Preflight keeps watching OBS; clicking the icon opens the window again.

**Fixes from bug reports**
- Web views, browsers, launchers and desktop programs are no longer taken for games; old entries like "webkitwebprocess" are removed. A test with no game says so instead of scoring the game.
- Linux capture cards show the right resolution (OBS packs it in 32-bit halves).
- Two Desktop Audio sources on the same device are flagged (viewers may hear the game twice).
- Mic vs game says "Couldn't compare" when no game sound was heard.
- The all-games preset advice and the Fix list agree.
- Mentions the vkcapture Game Capture source when that plugin is installed.
- Settings that are already fine no longer carry fix text (CS2 MSAA).
- Logs keep normal activity again (they only kept warnings since the rename); stopping a test is no longer logged as a warning.
- Viewer preview uses the recording that was already running when you test during a stream (it's never offered for deletion).
- Reports include game settings files in full only for the game you tested or are playing.

**Releases**
- A Release workflow publishes a GitHub Release when a version tag arrives, after checking that the tag, Cargo.toml and download/version.txt match. Installs never depend on it.

## v0.1.0-beta.4

- **Install from the repository**: the finished app now lives in the repo's `download/` folder, so a new version is just an upload. No GitHub Releases, tags or workflows.
- **One line to install**: `curl -fsSL https://raw.githubusercontent.com/Matt-B-007/Stream-Preflight/main/install.sh | sh`.
- **Updates** read `download/version.txt` and check each download against its SHA-256 before installing. Clear messages if GitHub is still catching up after an upload.
- Downloads are gzipped (about 6 MB instead of 14 MB).
- Includes everything from beta.3, which couldn't be installed from GitHub.

## v0.1.0-beta.3

- **First-time welcome** in three steps: what Preflight does, connect OBS, and how you stream. Empty states and one-time hints so nothing looks broken before the first test.
- **In-flight**: a page just for when you're live. It opens by itself when you start streaming (never over your game): live time, one verdict, bitrate, dropped and skipped frames, recording, a 10-minute bitrate graph and plain notes when something goes wrong.
- **Sidebar**: Pre-flight, In-flight and Post-flight. It folds to icons with names on hover and badges (Ctrl+B), and folds by itself on narrow windows.
- **Simpler screens**: one message per screen, one verdict at the top, the test choice folded to one line, and the fix shown as an instruction first with quiet choices underneath and an "All fixes" list.
- **Settings in five tabs**: General, OBS & PCs, Tray & notifications, Privacy & data, Updates & about.
- **Betas**: any version with a dash counts as a beta; beta builds look for betas; "Switch back to stable".
- **Install**: the one-line command finds the newest release, including betas when there's no stable release yet.
- **GitHub**: checks that build and test every push, and a release workflow that builds and publishes the Linux download from a tag.
- Linux only for now.

## v0.1.1

- **One-line install**: `install.sh` for Linux and `install.ps1` for Windows download the newest release, check it against SHA256SUMS.txt, install it for you and add the menu or Start menu entry.
- **Update now**: when a new version is out, a banner on the main screen updates and restarts Preflight in one click. A notification appears if Preflight is in the tray.
- `--install` and `--version` options for scripts.

## v0.1.0 (first release)

The first public version, after 13 test builds.

- **New name**: Stream Preflight (was "Stream Pre-Flight Check"). Settings, history and the saved OBS password move over automatically.
- **New look**: a live readings strip, score dials, a glowing "Do this next" card, and one bright button in the Next bar.
- **Sidebar**: Pre-flight opens into your game, its style, and the steps Test, Fix, Your setup and Ready to go live. Post-flight holds Last stream and History.
- **Test step**: one checklist that ticks itself as OBS starts streaming and recording.
- **Two PCs**: connect to OBS on another PC, capture card and NDI checks, and fixes labelled "On your gaming PC" or "On your streaming PC".
- **Paired mode**: Preflight on both PCs, linked with a 6-digit code, home network only.
- **System tray** with status colours and notifications; "Is this a real stream?" when the Twitch test flag may still be on.
- **Install, update and uninstall**: per-user install with a menu entry (and Windows Settings › Apps entry), updates from GitHub Releases checked against SHA256SUMS, optional beta versions.
- **Bug reports** include post-flight numbers, test history, one setup for all games, what was on screen, the tray and two-PC details, with personal details removed.
