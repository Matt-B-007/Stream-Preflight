# Releasing Stream Preflight

A release is a signed GitHub Release made by the **Release** workflow when a version tag is pushed. Nobody uploads the program by hand.

## Steps

1. **Version**: set `version` in `Cargo.toml` (for example `0.1.0-beta.9`), then update `Cargo.lock` with `cargo update -p stream-preflight --offline`.
2. **Changelog**: add `## v0.1.0-beta.9` at the top of `CHANGELOG.md`: one line saying what the release is about, then bullets with bold leads. The release notes are taken from this section.
3. **Check**: `sh scripts/check.sh` must pass (exit code 0), then `sh scripts/check-release.sh v0.1.0-beta.9`.
4. **Upload** the repository (StowLock runs `scripts/check.sh` first).
5. **Tag**: push the tag `v0.1.0-beta.9` (StowLock can push it, or use **Releases › Draft a new release › Create new tag**, then close the page without publishing). A tag with a dash is published as a pre-release.
6. **AUR** (only if the packages are published there; after the release is published): `sh scripts/aur-update.sh v0.1.0-beta.9` updates both PKGBUILDs and, on Arch, their `.SRCINFO`. Try them with `makepkg -si`, then push each folder to its AUR repository. Details in [packaging/aur/README.md](packaging/aur/README.md).

## What the Release workflow does

1. Stops at once if the `MINISIGN_SECRET_KEY` secret is missing.
2. Installs Arch's packages (Qt 6, Kirigami, rustup, minisign, GitHub CLI), then runs `scripts/check.sh` and `scripts/check-release.sh` (the tag must match `Cargo.toml` and the top of the changelog).
3. Builds with `cargo build --release --locked` in an Arch Linux container (the program links Arch's Qt 6 and Kirigami) and runs the build's `--self-test --quick`.
4. Builds the pacman package `stream-preflight-bin.pkg.tar.zst` (`scripts/make-package.sh`, what the app's **Install** button uses), installs it in the container with `pacman -U` and runs it. Packs `stream-preflight-arch.gz` for the AUR package. Lists both in `SHA256SUMS` and signs that with minisign (the key is written to a temporary file, used, and deleted; it's never printed), then checks the signature against both public keys in `src/update.rs`.
5. Adds build provenance (public repositories only).
6. Creates a **draft** release, uploads the files, then publishes it. Until it's published, the app and the AUR package can't see it.

If a step fails, the run's summary says whether a draft was left behind. Delete it under **Releases** (or push the tag again after fixing the problem: an unfinished draft with the same tag is replaced automatically).

**"Error while loading the secret key file"** means the secret's contents are wrong (for example a missing line, or a password-protected key). Fix the secret under **Settings › Secrets and variables › Actions**; the workflow itself is fine.

## Keys

- The app and the AUR package trust two public keys: the main key (its secret is the `MINISIGN_SECRET_KEY` repository secret) and a backup key whose secret is kept offline and never in GitHub.
- If the main key is ever lost or exposed, sign with the backup key, then ship a version with a new main key. Use `-t "Stream Preflight vX.Y.Z"` with the release's tag: the app refuses a signature made for another version.
