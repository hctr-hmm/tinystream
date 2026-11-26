#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
set -eu

# Run from the repository root after building the x86_64 release binary.
version=$1
tool=$2
runtime=$3
packaging=desktop/packaging
app=dev.tinystream.app
name=tinystream-desktop-$version-x86_64
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
bundle=$temp/$name-linux
appdir=$temp/Tinystream.AppDir

mkdir -p "$bundle" "$appdir/usr/share/applications" "$appdir/usr/share/metainfo" "$appdir/usr/share/doc/tinystream-desktop" dist
install -m755 desktop/target/x86_64-unknown-linux-gnu/release/tinystream-desktop "$bundle/tinystream-desktop"
install -m755 "$packaging/install.sh" "$bundle/install.sh"
cp "$packaging/$app.desktop" "$packaging/$app.metainfo.xml" LICENSE "$bundle/"
cp desktop/README.md "$bundle/README.md"
licenses/collect.sh .native x86_64-unknown-linux-gnu desktop > "$bundle/THIRD_PARTY_LICENSES"

icons=$bundle/share/icons/hicolor
install -Dm644 assets/logos/logo.svg "$icons/scalable/apps/$app.svg"
for size in 16 24 32 48 64 128 256 512; do
    dir=$icons/${size}x$size/apps
    mkdir -p "$dir"
    rsvg-convert --width "$size" --height "$size" assets/logos/logo.svg > "$dir/$app.png"
done

desktop-file-validate "$bundle/$app.desktop"
appstreamcli validate --no-net "$bundle/$app.metainfo.xml"
tar -C "$temp" -czf "dist/$name-linux.tar.gz" "$name-linux"

install -Dm755 "$bundle/tinystream-desktop" "$appdir/usr/bin/tinystream-desktop"
install -m755 "$packaging/AppRun" "$appdir/AppRun"
cp "$bundle/$app.desktop" "$appdir/usr/share/applications/"
cp "$bundle/$app.metainfo.xml" "$appdir/usr/share/metainfo/"
cp "$bundle/LICENSE" "$bundle/README.md" "$bundle/THIRD_PARTY_LICENSES" "$appdir/usr/share/doc/tinystream-desktop/"
cp -R "$bundle/share/icons" "$appdir/usr/share/"
ln -s "usr/share/applications/$app.desktop" "$appdir/$app.desktop"
ln -s "usr/share/icons/hicolor/256x256/apps/$app.png" "$appdir/$app.png"
ln -s "$app.png" "$appdir/.DirIcon"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream --runtime-file "$runtime" "$appdir" "dist/$name.AppImage"

(
    cd dist
    sha256sum "$name-linux.tar.gz" > "$name-linux.tar.gz.sha256"
    sha256sum "$name.AppImage" > "$name.AppImage.sha256"
)
