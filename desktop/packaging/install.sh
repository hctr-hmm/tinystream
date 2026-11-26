#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
set -eu

if [ "$#" -gt 1 ]; then
    printf 'Usage: %s [prefix]\n' "$0" >&2
    exit 2
fi

prefix=${1:-"$HOME/.local"}
src=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=$prefix/share
app=dev.tinystream.app

install -Dm755 "$src/tinystream-desktop" "$prefix/bin/tinystream-desktop"
install -Dm644 "$src/$app.desktop" "$data/applications/$app.desktop"
install -Dm644 "$src/$app.metainfo.xml" "$data/metainfo/$app.metainfo.xml"
for icon in "$src"/share/icons/hicolor/*/apps/*; do
    dest=${icon#"$src"/share/}
    install -Dm644 "$icon" "$data/$dest"
done
for doc in LICENSE README.md THIRD_PARTY_LICENSES; do
    install -Dm644 "$src/$doc" "$data/doc/tinystream-desktop/$doc"
done

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$data/applications"
fi
if [ "$data" = "${XDG_DATA_HOME:-$HOME/.local/share}" ] && command -v xdg-mime >/dev/null 2>&1; then
    scheme=x-scheme-handler/tinystream
    if [ -z "$(xdg-mime query default "$scheme")" ]; then
        xdg-mime default "$app.desktop" "$scheme"
    fi
fi
