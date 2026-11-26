#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
set -eu

dynamic=$(LC_ALL=C readelf -d "$1")
if printf '%s\n' "$dynamic" | grep -Eq '\((RPATH|RUNPATH)\)'; then
    echo 'Unexpected RPATH or RUNPATH in the desktop binary' >&2
    exit 1
fi

# Check direct dependencies by soname. The system resolves their own dependencies.
needed=$(printf '%s\n' "$dynamic" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p')
for library in $needed; do
    case "$library" in
        ld-linux-x86-64.so.2|libc.so.6|libm.so.6|libdl.so.2|libpthread.so.0|librt.so.1|libgcc_s.so.1|libstdc++.so.6) ;;
        libEGL.so.1|libGL.so.1|libOpenGL.so.0|libvulkan.so.1) ;;
        libwayland-client.so.0|libwayland-cursor.so.0|libwayland-egl.so.1|libxkbcommon.so.0|libxkbcommon-x11.so.0) ;;
        libX11.so.6|libX11-xcb.so.1|libXext.so.6|libXcursor.so.1|libXi.so.6|libXinerama.so.1|libXrandr.so.2|libXrender.so.1|libxcb.so.1) ;;
        libasound.so.2|libdbus-1.so.3) ;;
        *) printf 'Unexpected desktop library: %s\n' "$library" >&2; exit 1 ;;
    esac
done

resolved=$(LC_ALL=C ldd "$1")
printf '%s\n' "$resolved"
if printf '%s\n' "$resolved" | grep -Fq '=> not found'; then
    exit 1
fi
