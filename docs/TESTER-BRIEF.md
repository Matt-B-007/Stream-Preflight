# Tester brief: Stream Preflight beta.15

Thanks for helping. This is the last beta before 1.0. Everything planned for 1.0 is in it, and the window is new: it's now built with KDE's Kirigami. This round is about finding what's wrong, confusing or missing, especially anything the new window broke.

## What it is

Stream Preflight checks your game, OBS and PC before you go live. You play for two minutes while OBS records; Preflight measures, then tells you the one thing to change next and where. It only reads settings. It never changes them, never controls OBS and never touches the game.

## What's new in beta.15

- **A new window**, built with Kirigami on Qt 6 (KDE's own toolkit). Every screen is redone in it: the Deck, Test, Fixes, Live, History, Setup, Settings, Help and the pop-ups. The tests, measurements and fixes inside are the same as in beta.14.
- **Install and update from the AUR** (`stream-preflight-bin`). The one-line installer and the self-updater are gone.

Please compare with beta.14 if you used it: anything missing, in the wrong place, hard to read, or that doesn't respond to a click or a key is worth a report.

From beta.14, still new for 1.0:

- **The Deck**: one score, four instruments (Game, OBS, PC, Network) and the next fixes.
- **Pick your test**: Record only (private) or Stream and record (tests your upload too, hidden from viewers with Twitch's bandwidth test or a YouTube unlisted stream).
- **Also running** before a test, and results that explain what caused a problem.
- **Live** shows where each output is going and says whether a problem is your upload or your PC.

## What you need

- Arch Linux or an Arch-based system such as CachyOS (KDE or GNOME, Wayland or X11), OBS 30 or newer with the WebSocket server on, and a game.
- About 30 minutes for the main checks; longer if you can test a real stream.

## How to install

```sh
paru -S stream-preflight-bin
```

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
