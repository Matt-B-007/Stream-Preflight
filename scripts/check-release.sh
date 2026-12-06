#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Used by the Release workflow (and handy to run yourself before tagging):
#
#   sh scripts/check-release.sh v0.1.0-beta.11
#
# Checks that the tag, Cargo.toml, the top entry of CHANGELOG.md and the AUR
# PKGBUILDs all name the same version.
set -eu

TAG="${1:?usage: scripts/check-release.sh <tag, like v0.1.0-beta.11>}"
V="${TAG#v}"
cd "$(dirname "$0")/.." || exit 1
fail() {
    echo "::error::$*" >&2
    echo "Release check failed: $*" >&2
    exit 1
}

CARGO="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[ "$V" = "$CARGO" ] || fail "the tag is v$V but Cargo.toml says $CARGO"

TOP="$(sed -n 's/^## v\([^ ]*\).*/\1/p' CHANGELOG.md | head -n 1)"
[ "$V" = "$TOP" ] || fail "the tag is v$V but the top of CHANGELOG.md is v${TOP:-nothing}"

for p in packaging/aur/*/PKGBUILD; do
    [ -f "$p" ] || continue
    PT="$(sed -n 's/^_tag=//p' "$p" | head -n 1)"
    [ "$PT" = "v$V" ] || fail "$p is for $PT, not v$V (run scripts/aur-update.sh, or set _tag and pkgver)"
done

echo "OK: v$V · the tag, Cargo.toml, CHANGELOG.md and the AUR PKGBUILDs agree"
