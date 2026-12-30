# Questions and answers

## Getting started

**Does it change my OBS or game settings?**
No. It reads them and tells you what to change and where. You make the change yourself, and Preflight notices when you have.

**Will it get me banned by anti-cheat?**
It doesn't touch the game: no memory reading, no injection, no hooks, no overlays. It reads settings files and asks the system how busy your CPU and GPU are, the same as a system monitor.

**Does it control OBS?**
No. You press Record (or Stream) in OBS yourself. Preflight notices and measures.

**OBS won't connect.**
In OBS, open **Tools › WebSocket Server Settings**, tick **Enable WebSocket server**, and copy the password with **Show Connect Info**. Preflight's Connect OBS page has drawings of each step. The line under the password box says what's wrong: OBS isn't open, the server is off, or the password didn't work.

**Which games does it know?**
Popular games have their own profiles, and an automatic reader covers many Unity, Unreal, Source and Godot games from Steam, Heroic, Lutris, Bottles and others, plus Minecraft from any launcher. Any other game still gets a full test; only the game-settings advice is general.

## The test

**Record only or Stream and record?**
**Record only** is private: nobody sees it. It checks your game, the encoder and your PC, but not your upload. **Stream and record** also tests your upload and dropped frames. Viewers don't see it: on Twitch you add `?bandwidthtest=true` to the end of your stream key in OBS (Preflight shows where, and reminds you to take it off afterwards); on YouTube you use an unlisted stream. Kick has no hidden test mode, so Preflight offers to measure your next real stream instead.

**What's "Also running"?**
Programs that often affect a stream: game stores that download (Steam, Heroic), cloud sync and torrents that upload, music players and browsers playing sound that Desktop Audio would pick up, voice chat, and other recorders that use the GPU encoder. Preflight reads program names only, never window titles. Keep open what you'll have open while you stream, so the test matches real life.

**It says Steam caused my dropped frames. How does it know?**
It only says that when the frames were dropped while your PC was downloading heavily, and Steam was the store that was busy. If frames dropped with nothing else downloading or uploading, it says so instead: that points to your connection or the route to the server.

**It says Spotify was in my stream.**
Spotify (or a browser) played sound while OBS's Desktop Audio was on, so viewers would hear it too, and copyrighted music can get streams muted or VODs taken down. Pause it while live, or capture only the game's sound with a per-app audio capture such as the obs-pipewire-audio-capture plugin.

**Can I hide Preflight while the test runs?**
Yes. **Hide to tray (keeps measuring)** under the test, or minimize it. Turn on **Notify me when it's done** (and **Play a sound too**) to hear when to stop recording.

**What happens to the test recording?**
It stays where OBS saved it. Preflight offers to delete it afterwards, and **Settings** can delete test recordings automatically. It never deletes anything else.

**Can it measure without starting a test?**
Yes: turn on **Measure every recording by itself** (Test, or **Settings › OBS & PCs**). Then every OBS recording of a minute or more with a game running is measured, up to 10 minutes. With it on, Preflight never offers any recording for deletion. It needs the window opened once; after that it also works from the tray.

## Scores

**What do the numbers mean?**
**How smooth it ran** is measured by a test. **Your settings** is read from OBS, your game and your PC. The small score on the Deck is the weaker of the two, so it never hides a problem. 90 and up is Great, 75 and up Good, 50 and up Needs work, below that Rough.

**Where do the bitrate numbers come from?**
Each platform's own guidance, checked in December 2026: Twitch about 6000 kbps for 1080p60 with H.264 (higher only with Enhanced Broadcasting), YouTube about 17000 kbps for 1080p60 with H.264 or 12000 with AV1 or HEVC, and Kick up to about 8000 kbps. Preflight also keeps your bitrate under about 75% of your slowest measured upload.

## Updates and installing

**How do updates work?**
Click **Update available** at the top, then **Install**. Preflight checks GitHub's public release list once a day (you can turn that off in **Settings › About**), and never installs anything by itself. It checks the new version's signature, checksum and self-test, then pacman installs it and your desktop asks for your password. If a check fails, the version you have stays.

**I installed beta.14 or earlier with the one-line command.**
That copy can't update to beta.15 or later, which need Qt. Run `stream-preflight --uninstall` (your settings and history stay), then `paru -S stream-preflight-bin`.

**I used beta.8 or earlier. Where are my settings?**
Those versions used folders named `streampreflight`, and since beta.21 they aren't moved for you. If you've run beta.9 to beta.20 since then, it's already done. Otherwise close Preflight and rename them before you open the new version:

```sh
mv ~/.config/streampreflight ~/.config/stream-preflight
mv ~/.local/share/streampreflight ~/.local/share/stream-preflight
```

If a new folder already exists, check that it holds nothing you want to keep and remove it first.

**How do I remove it?**
With your package manager: `sudo pacman -R stream-preflight-bin` (or `stream-preflight`). Your settings and history in your home folder stay; delete `~/.config/stream-preflight` and `~/.local/share/stream-preflight` to remove them too.

## Privacy

**What does it send?**
Nothing by itself, except the optional update check and the optional upload speed test. Bug reports are saved on your PC for you to read first. See [PRIVACY.md](../PRIVACY.md) for the full list.
