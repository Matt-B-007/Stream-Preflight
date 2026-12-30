# Tester brief: Stream Preflight beta.25

Thanks for helping. This is the last beta before 1.0. Everything planned for 1.0 is in it, and the window is new: it's now built with KDE's Kirigami. This round is about finding what's wrong, confusing or missing, especially anything the new window broke.

## What it is

Stream Preflight checks your game, OBS and PC before you go live. You play for two minutes while OBS records; Preflight measures, then tells you the one thing to change next and where. It only reads settings. It never changes them, never controls OBS and never touches the game.

## What's new since beta.14

Beta.25 changes the Deck to one answer (**Not yet**, **Almost** or **Go**) with one checklist, tells you whether your last change helped, adds a **strip** for a small screen while you stream, and can **measure every recording by itself** (off until you turn it on). If the Deck ever says something is good that isn't, that's the report we want most.

Beta.24 can update itself: from the next version on, click **Update available › Install**.

Beta.23 is a calmer flow: Fixes leads with the change to make, Live tells you if you're ready before you stream, and a new user sees two steps and nothing else. Please say where you hesitated or didn't know what to click next.

Beta.22 makes every page give the same answer. If two pages ever say different things about the same test, stream or setting, that's the report we want most.

Beta.21 fixes the Deck never saying **Ready to go live** after a test, and tidies the code underneath. Because so much code moved, anything that behaves differently from beta.19 is worth a report.

Beta.19 makes **bug reports** far more useful and fixes numbers that didn't agree. If something goes wrong, save a report **right after it happens** (or right after reopening Preflight, if it crashed): it lists the last things you did.

Beta.18 is beta.17 made for **CachyOS only**: the Windows code is gone and nothing you see has changed. Everything below (from beta.17) is what to test.

Beta.17 has the **simpler layout**: the same checks and advice, in fewer places. Please say if anything you used before is now hard to find.

- **Five pages:** Deck, Test, Fixes, Live, History. Setup is now **Details**. The Ready page is gone: the Deck tells you when you're ready, with a last look before you go live.
- **Fixes moves on by itself** when it sees the change in OBS, and ends on the Deck.
- **One problem line** in the same place on every page (OBS not reachable, a test waiting).
- **Settings** has six tabs; how you stream is in Settings › General (or click the game in the top bar for one game).

Earlier in this round (beta.15):

- **A new window**, built with Kirigami on Qt 6 (KDE's own toolkit). Every screen is redone in it. The tests, measurements and fixes inside are the same as in beta.14.
- **Install** with the three commands in the README, then **update** with the Install button in the app.

Please compare with beta.14 if you used it: anything missing, in the wrong place, hard to read, or that doesn't respond to a click or a key is worth a report.

From beta.14, still new for 1.0:

- **Pick your test**: Record only (private) or Stream and record (tests your upload too, hidden from viewers with Twitch's bandwidth test or a YouTube unlisted stream).
- **Also running** before a test, and results that explain what caused a problem.
- **Live** shows where each output is going and says whether a problem is your upload or your PC.

## What you need

- CachyOS (KDE Plasma recommended, Wayland or X11), OBS 30 or newer with the WebSocket server on, and a game.
- About 30 minutes for the main checks; longer if you can test a real stream.

## How to install

Follow **Install** in the [README](../README.md). From beta.24 on, use the Install button in the app instead.

Installed beta.14 or earlier with the old one-line command? Run `stream-preflight --uninstall` first (settings and history stay).

## What to try

Follow [TESTING.md](TESTING.md). If you're short on time, these matter most:

1. Connect OBS from scratch.
2. Run a **Record only** test with Steam, a music player and Discord open. Check what **Also running** and the results say.
3. Run a **Stream and record** test (Twitch bandwidth test or YouTube unlisted).
4. Make one fix, then **Check my changes**.
5. Stream for real for a few minutes and watch Live.

## What to tell us

- Anything that's wrong, crashes or looks broken.
- Anything you had to read twice, or a word you didn't understand.
- Any advice that seems wrong for your game, platform or hardware.
- Anything that should be private but shows up in a bug report.

For each problem: what you did, what you expected, what happened. **? › Report a problem** saves a report you can read first; attach it to a GitHub issue at https://github.com/Matt-B-007/Stream-Preflight/issues. Nothing is sent unless you choose to.

## Privacy

Preflight reads program names, never window titles; it never collects stream keys, passwords, chat, audio or video. Reports remove your home folder, user name, PC name, IPs and OBS scene and source names. Details in [PRIVACY.md](../PRIVACY.md).
