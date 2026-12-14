#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later

set -eu
cd "$(dirname "$0")/../.."
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
cp desktop/packaging/install.sh desktop/app/resources/org.getcobia.app.desktop "$d/"
cd "$d"
mkdir -p icons/hicolor
touch org.getcobia.app.metainfo.xml README.md LICENSE THIRD_PARTY_LICENSES
cat > cobia-desktop <<'STUB'
#!/bin/sh
printf '%s\n' "$0" "$@" > "$TEST_OUTPUT"
STUB
export TEST_OUTPUT="$d/out"
if sh install.sh --prefix= >/dev/null 2>&1; then exit 1; fi
if sh install.sh --prefix '' >/dev/null 2>&1; then exit 1; fi
for suffix in 'hello & | slash\' 'quote"ok' 'percent%U' 'cash$five`ok'; do
  p="$d/$suffix"
  rm -f "$TEST_OUTPUT"
  sh install.sh --prefix "$p///" >/dev/null 2>&1
  gio launch "$p/share/applications/org.getcobia.app.desktop" cobia://test
  for i in $(seq 1 100); do
    [ -s "$TEST_OUTPUT" ] && break
    sleep .02
  done
  test "$(head -1 "$TEST_OUTPUT")" = "$p/bin/cobia-desktop"
  grep -qx 'cobia://test' "$TEST_OUTPUT"
  sh install.sh --prefix="$p/" --uninstall >/dev/null 2>&1
  test ! -e "$p/bin/cobia-desktop"
done
