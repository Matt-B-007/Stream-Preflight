#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Prints the release notes for a tag: its CHANGELOG.md section, then the
# AUR install line.
#
#   sh scripts/release-notes.sh v0.1.0-beta.8
set -eu

tag="${1:?usage: scripts/release-notes.sh <tag>}"
cd "$(dirname "$0")/.." || exit 1
v="${tag#v}"

notes="$(awk -v head="## v$v" '$0 == head { f = 1; next } /^## / { if (f) exit } f' CHANGELOG.md)"
if [ -z "$notes" ]; then
    notes="Stream Preflight $tag"
fi
printf '%s\n\n' "$notes"
printf 'Install or update from the AUR:\n\n'
printf '    paru -S stream-preflight-bin     (or yay -S, or stream-preflight to build from source)\n\n'
printf 'stream-preflight-arch.gz is the build the AUR package installs. It is checked against SHA256SUMS, which is signed (SHA256SUMS.minisig).\n'
