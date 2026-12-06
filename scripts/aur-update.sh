#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Updates the two AUR PKGBUILDs for a release: pkgver, _tag and checksums,
# then writes each .SRCINFO when makepkg is installed.
#
#   sh scripts/aur-update.sh v0.1.0-beta.14 [folder with the release files]
#
# The folder holds stream-preflight-arch.gz, SHA256SUMS and
# SHA256SUMS.minisig from the GitHub release. Without it, they're downloaded.
# The source tarball's checksum needs the tag on GitHub, so it's downloaded.
set -eu

TAG="${1:-}"
DIR="${2:-}"
REPO="Matt-B-007/Stream-Preflight"
case "$TAG" in
    v[0-9]*) ;;
    *)
        echo "Usage: sh scripts/aur-update.sh vX.Y.Z[-beta.N] [release folder]" >&2
        exit 2
        ;;
esac
cd "$(dirname "$0")/.."

# pacman's version: no dashes, and 0.1.0beta14 sorts before 0.1.0.
VER="${TAG#v}"
PKGVER="$(printf '%s' "$VER" | sed 's/-//; s/\.\([0-9][0-9]*\)$/\1/')"
case "$VER" in
    *-*) ;;
    *) PKGVER="$VER" ;;
esac

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
if [ -z "$DIR" ]; then
    DIR="$TMP/release"
    mkdir -p "$DIR"
    for f in stream-preflight-arch.gz SHA256SUMS SHA256SUMS.minisig; do
        curl -fsSL -o "$DIR/$f" "https://github.com/$REPO/releases/download/$TAG/$f"
    done
fi
for f in stream-preflight-arch.gz SHA256SUMS SHA256SUMS.minisig; do
    if [ ! -f "$DIR/$f" ]; then
        echo "Missing $DIR/$f" >&2
        exit 1
    fi
done

sum() {
    sha256sum "$1" | cut -d' ' -f1
}

# AUR_SRC_SUM skips the download (for a check without network).
SRC_SUM="${AUR_SRC_SUM:-}"
if [ -z "$SRC_SUM" ]; then
    curl -fsSL -o "$TMP/src.tar.gz" "https://github.com/$REPO/archive/refs/tags/$TAG.tar.gz"
    SRC_SUM="$(sum "$TMP/src.tar.gz")"
fi

# set_field FILE NAME VALUE: replaces "NAME=..." at the start of a line.
set_field() {
    sed -i "s|^$2=.*|$2=$3|" "$1"
}

# set_sums FILE SUM...: replaces the sha256sums=(...) block.
set_sums() {
    file="$1"
    shift
    {
        printf "sha256sums=('%s'" "$1"
        shift
        for s in "$@"; do
            printf "\n            '%s'" "$s"
        done
        printf ')\n'
    } > "$TMP/sums"
    awk -v repl="$TMP/sums" '
        /^sha256sums=\(/ { skip = 1; while ((getline line < repl) > 0) print line }
        skip { if ($0 ~ /\)$/) { skip = 0 } ; next }
        { print }
    ' "$file" > "$TMP/pkgbuild"
    cat "$TMP/pkgbuild" > "$file"
}

for p in packaging/aur/stream-preflight/PKGBUILD packaging/aur/stream-preflight-bin/PKGBUILD; do
    set_field "$p" _tag "$TAG"
    set_field "$p" pkgver "$PKGVER"
    set_field "$p" pkgrel 1
done

set_sums packaging/aur/stream-preflight/PKGBUILD "$SRC_SUM"
set_sums packaging/aur/stream-preflight-bin/PKGBUILD \
    "$(sum "$DIR/stream-preflight-arch.gz")" \
    "$(sum "$DIR/SHA256SUMS")" \
    "$(sum "$DIR/SHA256SUMS.minisig")" \
    "$(sum packaging/linux/stream-preflight.desktop)" \
    "$(sum assets/icon/icon.svg)" \
    "$(sum assets/icon/icon-256.png)"

if command -v makepkg >/dev/null 2>&1; then
    for d in packaging/aur/stream-preflight packaging/aur/stream-preflight-bin; do
        (cd "$d" && makepkg --printsrcinfo > .SRCINFO)
    done
    echo "Updated both PKGBUILDs and .SRCINFO files for $TAG ($PKGVER)."
else
    echo "Updated both PKGBUILDs for $TAG ($PKGVER). Run makepkg --printsrcinfo > .SRCINFO in each folder on Arch."
fi
