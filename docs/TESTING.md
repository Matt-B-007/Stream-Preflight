# Test checklist for beta.24 (the 1.0 candidate)

Everything planned for 1.0 is in beta.24, on CachyOS. Work through this list on a real setup before 1.0. Tick each line, and note the version, desktop (KDE or GNOME, Wayland or X11), GPU and OBS version at the top of your notes.

If something goes wrong: **Help › Report a problem**, read the report, and attach it to a GitHub issue.

## 1. Install

- [ ] Old one-line install from beta.14 present: `stream-preflight --uninstall` removes it and keeps settings and history.
- [ ] Beta.14's own updater doesn't offer beta.15 or later (they need Qt, so they're AUR only).
- [ ] Update button (from beta.24 on): **Update available › Install** downloads, asks for your password in a KDE prompt, installs and offers **Restart Preflight**, which opens the new version.
- [ ] Cancelling the password prompt says nothing was changed, and **Try again** works.
- [ ] AUR, binary: `packaging/aur/stream-preflight-bin` builds with `makepkg -si`, checks the signature in `prepare()`, pulls in Qt 6 and Kirigami, and installs to `/usr/bin` with one menu entry and the icon.
- [ ] AUR, source: `packaging/aur/stream-preflight` builds, runs its tests and installs.
- [ ] After an AUR install there's only one Stream Preflight in the app menu (the app doesn't add a second one).
- [ ] `stream-preflight --update`, `--rollback` and `--install` point to Settings › About.
- [ ] Settings and history from beta.14 are all still there.

## 1b. The new window

- [ ] It opens at a sensible size, with the right icon in the taskbar and the app name in the title.
- [ ] With `qqc2-desktop-style` installed (KDE), checkboxes, switches, menus and text boxes look like the rest of Plasma; without it, they still work.
- [ ] Dark, light and system theme all look right, and system follows the desktop when it changes.
- [ ] Display scaling (100%, 125%, 150%, 200%) and Settings › General › Text size keep everything readable, with nothing cut off.
- [ ] Every page and pop-up can be reached and used with the keyboard alone (Tab, Space, Enter, Esc, Alt+1 to Alt+6, Ctrl+K, Ctrl+,).
- [ ] With a screen reader (Orca), buttons, checkboxes, the rail and the test choices say their name and state.
- [ ] Minimising, closing to the tray and opening from the tray work on CachyOS with KDE Wayland and KDE X11.
- [ ] The viewer preview pop-up shows both pictures; Earlier, Later and Zoom to actual size work.
- [ ] Nothing in beta.14's window is missing. Anything missing goes in a report.

## 2. First run and connecting

- [ ] Fresh settings (move `~/.config/stream-preflight` aside): the Deck shows only Get started. Once OBS connects, the style and platforms appear there, and **Next: the 1-minute test** opens Test.
- [ ] Closing OBS later doesn't bring Get started back.
- [ ] Connect OBS: the three drawings match OBS; pasting the password connects within a second.
- [ ] Wrong password, OBS closed, WebSocket server off: each gives its own one-line reason and clears by itself once fixed.
- [ ] The password is remembered after restart; a mistyped password never replaces a working one.

## 3. The Deck (home)

- [ ] With something important to fix: **Not yet**, how many things, and **Fix this first** with the change and why. The number matches the Fixes badge. **Show me how** opens that fix, also after you chose **Later** for it.
- [ ] Nothing left to fix: **Almost** until the checks and your two ticks are done, then **Go**.
- [ ] The small score says 0 to 100; hovering explains which two scores it comes from. It never makes the word say Go.
- [ ] **Preflight checklist:** Game, Encoder, Upload and Mic match your last test and OBS. Mute your mic in OBS: its line turns amber within about 15 seconds. Before any test, the lines are dashed circles, not ticks.
- [ ] **Don't check again** hides a line for good; the ticks reset when Preflight restarts.
- [ ] Lower your bitrate through Fixes, then stream for 5 minutes or more: the Deck says whether lost frames went down, with both numbers. Do the same with a game fix and a new test in the same game.
- [ ] There is no bar at the bottom of any page.
- [ ] **Last stream** shows the bitrate line and dropped frames after a stream.
- [ ] Narrow the window to about 1000 px: nothing overlaps.

## 4. Start a test

- [ ] **Record only** and **Stream and record** switch with a click, Tab and Space.
- [ ] **Remember my choice** on: the choice is still there after a restart. Off: it starts on Record only.
- [ ] **Quick check (1 minute)** gives a 1-minute test.
- [ ] Stream and record with Twitch: the info box and the `?bandwidthtest=true` row appear; **Copy** copies it; after the test you're reminded to remove it.
- [ ] Stream and record with YouTube: the Unlisted row appears. With Kick: **Measure my next real stream** is offered.
- [ ] **Also running** lists what's open within about 3 seconds:
  - [ ] Steam idle says Idle; Steam downloading something says Downloading.
  - [ ] Spotify or a browser playing music says In Desktop Audio; paused says Fine.
  - [ ] Discord says Fine.
  - [ ] Nothing in the list shows a window title, song or page name.
- [ ] The checklist ticks OBS connected, game running and Record as they happen.

- [ ] **Measure every recording by itself** is off at first. Turn it on, open the Deck and press record in OBS: **Measuring** shows within about 5 seconds. Stop after two minutes: the result shows. The recording file is still there and never offered for deletion.
- [ ] A recording under a minute, or with no game running, says so and keeps your last result.
- [ ] Start recording and then streaming: the measuring stops and Live takes over.

## 5. During the test

- [ ] The countdown and bar run; at zero the heading changes to keep playing a few seconds, then to stop recording.
- [ ] The tiles show GPU (or CPU), Encoder, Skipped frames and Game audio with a word under each.
- [ ] The checklist ticks OBS recording, game running, game audio heard and two minutes of play.
- [ ] **Hide to tray (keeps measuring)** hides the window; the tray shows testing; the notification (and sound, if on) arrives when it's time to stop.
- [ ] **Stop the test** stops it.

## 6. Test results

- [ ] The headline is one plain sentence; with nothing wrong in the PC but something around it, it says "Your PC is ready. … around it aren't."
- [ ] Chips show the test type, length, game and "Tested with … open".
- [ ] **What else affected the test**:
  - [ ] Steam downloading during a stream-and-record test with dropped frames: "Steam's download caused your dropped frames", and the main button says **Test again with Steam paused**.
  - [ ] The same in a record-only test: "Steam was downloading during the test" (no blame for drops).
  - [ ] Dropped frames with nothing downloading: "Nothing else on this PC caused the dropped frames."
  - [ ] Music playing with Desktop Audio on: "Spotify was in your stream."
  - [ ] Another recorder on the GPU encoder (for example GPU Screen Recorder): "… also used the GPU encoder."
  - [ ] Programs that made no difference are listed as such.
- [ ] Stream and record: **Upload during the test** shows the upload line, OBS upload, dropped, skipped and encoder users.
- [ ] Record only: **This test** shows GPU, skipped, game FPS and encoder users, with the link to test streaming too.
- [ ] After making a fix, the main button is **Check my changes**; the before-and-after card appears after the retest.
- [ ] The result is short: one line for each thing that affected the test. **Every number from this test** opens Details. The viewer preview link and the test recording row still work.
- [ ] Before a test, the **Options** line says how Remember, Quick check, Notify and Sound are set; opening it shows the four checkboxes.
- [ ] A test that's waiting for OBS to record shows the problem line at the top, with **Why?**.

## 7. Fixes and Details

- [ ] The headline is the change to make; **This round** lists every fix, and clicking one opens it. **Later** goes on; **Don't suggest again** hides it, and Details › Not suggested again brings it back.
- [ ] Fixes go one at a time. For an OBS setting, **Watching OBS** shows; change it in OBS and click Apply: Preflight says so and opens the next fix about 2 seconds later (**Next fix now** skips the wait).
- [ ] For a game or PC setting, **I changed it** is there instead.
- [ ] After the last fix (nothing important skipped), you're back on the Deck.
- [ ] Close OBS while on a fix: the fix stays, and the problem line says Preflight can't reach OBS, with **Connect**.
- [ ] **Show me where** draws the right place in OBS.
- [ ] Details (Alt+6) lists OBS, game and PC settings. Typing in **Find a setting** narrows the list; **To look at** and **Not suggested** filter it, with counts.
- [ ] Details shows where Preflight looked for each game, saved setups (save one), the last test's numbers and Before Preflight.
- [ ] Advice matches your platform: Twitch 6000 kbps for 1080p60, YouTube 17000 (H.264) or 12000 (AV1/HEVC), Kick 8000. A 44.1 kHz sample rate isn't flagged.

## 8. Live

- [ ] Not streaming: it says the same as the Deck (things to fix, test first, a last look, or ready), and shows your last stream.
- [ ] Start streaming: Live opens by itself (if that's on) with the Live badge, the clock and one line saying how it's going.
- [ ] Tiles say **Dropped (your internet)** and **Skipped (your PC)**.
- [ ] Bitrate, Steady or Unsteady, and the graph with the dashed target line.
- [ ] **Shrink to a strip** makes the window a wide, low strip; Esc and the button bring back the size it had. On a 2560×720 screen the strip fills it.
- [ ] End the stream while the strip is open: it says **Not live** and how the stream went.
- [ ] **Where it's going** lists each stream and the recording with Good or Check.
- [ ] Unplug the network briefly: the amber message says it's your upload, not your PC, and a notification arrives (at most every 5 minutes).
- [ ] End the stream: the summary appears in History. History lists streams and tests (All / Streams / Tests); clicking a stream shows it on the right.
- [ ] Settings has six tabs: General, Look, OBS & PCs, Notifications & tray, Privacy & data, About.
- [ ] Clicking the game in the top bar offers **For this game:** Competitive, Balanced or Cinematic.
- [ ] The tray says **Watching OBS**, or **Ready to go live** when nothing important is left; while live, "viewers get a clean stream" or "viewers see stutter".

## 9. Keyboard and screen reader

- [ ] Tab reaches every rail item, checklist tick, test choice and button, with a visible lime focus ring.
- [ ] Alt+1 … Alt+5 open Deck, Test, Fixes, Live, History; Alt+6 opens Details. Ctrl+K and the search icon open command search. `?` lists shortcuts. Esc closes dialogs.
- [ ] With Orca on: rail items read their names and which one is selected; test choices read as radio buttons, checked or not; checklist lines read "…, done" or "…, waiting"; the Deck's checklist lines read "Upload: to look at, 9000 is too much" or "Mic: good, clear"; the big word reads with its line and score.

## 10. Appearance and comfort

- [ ] Dark and light both look right; text is readable everywhere.
- [ ] KDE: menus, text boxes and focus rings look at home.
- [ ] While a game is in front, Preflight's CPU use in Help stays low; minimized, it doesn't redraw.

## 11. Privacy

- [ ] **Report a problem**: "What you did" lists your last clicks and pages, and nothing you typed (try typing a password first).
- [ ] The report's "App and system" names your Qt, Kirigami, Plasma, OBS and graphics driver versions, and your screens.
- [ ] After a test, the Deck, Test and Fixes agree: same words for how it ran, and Test's "Fix first" is the first fix.
- [ ] After a stream that dropped frames, Fixes, Details and History give the same bitrate. Lower it in OBS: History says **Done**.
- [ ] "Preflight checking itself" says nothing looks wrong. If it lists something, that's a bug: send the report.
- [ ] Close OBS while on the Deck, then on Details: within about 15 seconds the top bar and the problem line say so. Open OBS again: both clear.
- [ ] Set the bitrate above your platform's limit with the upload test off: Fixes lists it.
- [ ] **Report a problem**: the report shows no home folder, user or PC name, IP or MAC address, stream key, scene or source names, window titles or song names.
- [ ] `stream-preflight --report` includes the newest test and the last log lines, with the same things removed.
- [ ] With the update check and speed test off, Preflight makes no network connections (check with `ss -tp` or a firewall log).

## 12. Two PCs and the tray (if you have them)

- [ ] Paired mode links with the 6-digit code; the gaming PC's readings appear.
- [ ] The tray icon colour follows OBS not connected, ready, things to fix, testing and live.
- [ ] Start at login and start in the tray work after a reboot.
