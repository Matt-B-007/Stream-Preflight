# AUR packages

Two packages, one folder each:

| Package | What it installs |
|---|---|
| `stream-preflight-bin` | The signed release build from GitHub (`stream-preflight-arch.gz`, built in an Arch container). `prepare()` checks `SHA256SUMS` against the maintainer's minisign keys (either one) and the program against `SHA256SUMS` |
| `stream-preflight` | Built from the tagged source with `cargo build --frozen --release`, tests included |

Both depend on Qt 6 (`qt6-base`, `qt6-declarative`) and `kirigami`, with `qqc2-desktop-style` optional for KDE's look. Both install `/usr/bin/stream-preflight`, the menu entry (`packaging/linux/stream-preflight.desktop`) and the icons. Installed in `/usr`, the app doesn't add its own menu entry. Its **Install** button can update `stream-preflight-bin` with the same package from the GitHub release ([`packaging/release`](../release)); pacman sees both as one package. For `stream-preflight` (source) it only says a new version is out.

## After each release

1. Publish the GitHub release as usual (see [RELEASING.md](../../RELEASING.md)).
2. Update both PKGBUILDs (version and checksums):

   ```sh
   sh scripts/aur-update.sh v0.1.0-beta.24
   ```

   It downloads the release files and the source tarball to work out the checksums. Give it a folder as the second argument to use release files you already have. On Arch it also writes each `.SRCINFO`.
3. Try both: `cd packaging/aur/stream-preflight-bin && makepkg -si`, then the same for `stream-preflight`.
4. Copy each folder's `PKGBUILD` and `.SRCINFO` into its AUR git repository (`ssh://aur@aur.archlinux.org/stream-preflight-bin.git` and `.../stream-preflight.git`), commit and push.

`pkgver` has no dash: `0.1.0-beta.24` becomes `0.1.0beta24`, which pacman sorts before `0.1.0`, so 1.0 upgrades cleanly.

`scripts/check.sh` checks both PKGBUILDs with `bash -n` and shellcheck.
