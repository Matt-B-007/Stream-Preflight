# Privacy

Stream Preflight runs on your PC and keeps what it learns on your PC. There's no account, no analytics and no advertising, and nothing is sent anywhere unless you choose to send it.

## What it reads

| What | Why | What it keeps |
|---|---|---|
| OBS settings, through OBS's WebSocket server | To check your encoder, bitrate, audio and recording settings | The settings themselves. Scene and source names are shown in the app but never put in reports |
| Your game's settings files | To check frame-rate caps, upscaling and other settings that affect the stream | The settings Preflight checks |
| How busy your CPU, GPU and video encoder are | To measure a test and watch a stream | Numbers only |
| The names of running programs | To spot your game, and for "Also running": downloads, music, voice chat and other recorders | Program names only (for example "Steam"), **never window titles** |
| Which programs are playing sound (Linux, through PipeWire) | To tell you when music would be heard in your stream | The program's name only, never the song, video or page title |
| Your PC's total network use during a test | To tell when a download or upload competed with your stream | Totals in kbps for the whole PC, never which site or address |
| Upload speed (optional, during a scan) | To suggest a bitrate your connection can carry | The measured speed |

## What it never collects

Stream keys, passwords, tokens, account names, email addresses, chat, audio, video, IP or MAC addresses, Wi-Fi names, serial numbers or product keys. Preflight never reads OBS's `service.json` (where your stream key lives) or the settings files of OBS plugins.

## Network use

Only two things use the internet by themselves, and both can be turned off:

- **The update check**, once a day (and at start while an update you haven't installed is waiting): it reads GitHub's public list of this project's releases. **Settings › About** turns it off. If your PC's DNS can't find GitHub, it asks Cloudflare, then Google, for GitHub's address (only the name `api.github.com` is sent); that can be turned off on its own in **Settings › Privacy & data**.
- **Installing an update**, only when you click **Install**: it downloads the package, its checksum and its signature from this project's GitHub release.
- **The upload speed test** during a scan. **Settings › Privacy & data** turns it off.

Paired mode (two PCs) talks only to computers on your home network, and only after you've typed the 6-digit code.

## Bug reports

**Report a problem** saves a report on your PC and shows you everything in it before you do anything with it. Nothing is sent: you decide whether to attach it to an issue. Before it's saved, these are replaced:

| Removed | Replaced with |
|---|---|
| Your home folder | `~` |
| Your user and PC names | `<user>`, `<host>` |
| Steam IDs | `<steamid>` |
| IP and MAC addresses | `<ip>`, `<mac>` |
| Keys and tokens | `<secret>` |
| Player names, and OBS scene and source names | removed |

A report also holds:

- The last buttons you clicked and pages you opened, by name. What you type is never kept, and neither are passwords, paths, addresses or names passed along with a click.
- Warnings, errors and crash notes from this session and the ones before.
- The versions of a fixed list of packages (Qt, Kirigami, Plasma, OBS, PipeWire, the graphics driver and Preflight), and your screens' size, scale and refresh rate.

Reports, logs and crash notes delete themselves after 14 days.

## Your OBS password

It's stored in a file only your user can read. It's saved only after it has connected successfully.

## What it changes

Nothing outside its own files. Preflight never edits game or OBS settings and never controls OBS. The only files it deletes are its own test recordings (when you choose to) and its own files when you uninstall.

## Questions

Open an issue on GitHub, or see [SECURITY.md](SECURITY.md) to report a security problem privately.
