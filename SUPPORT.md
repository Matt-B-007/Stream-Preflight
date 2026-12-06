# Getting help

## Something isn't working

1. Make sure you have the newest version: **Settings › Updates › Check now**, or run the install line again.
2. Save a bug report: **Help (?) › Report a problem › Save to file** (or run `stream-preflight --report`). It's saved on your PC so you can read it first. User names, home folders, Steam IDs, scene and source names and addresses are removed.
3. [Open an issue](https://github.com/Matt-B-007/Stream-Preflight/issues/new?template=bug_report.yml) and attach the report.

## If it won't start

- Run `stream-preflight --self-test` in a terminal and include what it prints.
- Updates come from the AUR. To go back to an earlier version, use your package cache (for example `sudo pacman -U /var/cache/pacman/pkg/stream-preflight-bin-…`) or the `downgrade` tool.

## Questions and ideas

Open an issue describing what you'd like. Please don't include stream keys, passwords or anything else private; Preflight never needs them.

## Security problems

Please don't open a public issue. See [SECURITY.md](SECURITY.md).
