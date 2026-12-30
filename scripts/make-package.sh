#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the pacman package for a GitHub release from a finished program.
#
#   sh scripts/make-package.sh target/release/stream-preflight v0.1.0-beta.25 dist
#
# Writes dist/stream-preflight-bin.pkg.tar.zst. The name has no version in it:
# Preflight's Update button looks for exactly this file.
set -eu

prog="${1:-}"
tag="${2:-}"
out="${3:-}"
if [ -z "$prog" ] || [ -z "$tag" ] || [ -z "$out" ]; then
    echo "Usage: sh scripts/make-package.sh PROGRAM vX.Y.Z[-beta.N] OUTPUT_FOLDER" >&2
    exit 2
fi
cd "$(dirname "$0")/.." || exit 1
[ -x "$prog" ] || { echo "Not a program: $prog" >&2; exit 1; }

# pacman's version has no dash: 0.1.0-beta.25 becomes 0.1.0beta25.
ver="$(printf '%s' "${tag#v}" | sed 's/-beta\./beta/; s/-rc\./rc/')"
case "$ver" in
    [0-9]*-* | [!0-9]* | "")
        echo "Can't turn $tag into a pacman version." >&2
        exit 1
        ;;
esac

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
sed "s/^pkgver=.*/pkgver=$ver/" packaging/release/PKGBUILD > "$work/PKGBUILD"
cp "$prog" "$work/stream-preflight"
cp packaging/linux/stream-preflight.desktop assets/icon/icon.svg assets/icon/icon-256.png "$work/"

# makepkg won't run as root, and a GitHub Actions container is root: use the
# unprivileged "nobody" id there. --nodeps: nothing is compiled here.
run() {
    if [ "$(id -u)" -eq 0 ]; then
        chown -R 65534:65534 "$work"
        setpriv --reuid=65534 --regid=65534 --clear-groups "$@"
    else
        "$@"
    fi
}
run env -C "$work" HOME="$work" PKGDEST="$work" BUILDDIR="$work/build" PKGEXT=.pkg.tar.zst \
    PACKAGER="Matt-B-007 <Matt-B-007@users.noreply.github.com>" makepkg --force --nodeps --noconfirm

mkdir -p "$out"
cp "$work/stream-preflight-bin-$ver-1-x86_64.pkg.tar.zst" "$out/stream-preflight-bin.pkg.tar.zst"
echo "Made $out/stream-preflight-bin.pkg.tar.zst (version $ver-1)"
