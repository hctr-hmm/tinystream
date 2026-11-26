// SPDX-License-Identifier: AGPL-3.0-or-later

use std::process::Command;
use std::{env, fs, path::Path};

use native_support::Build;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let b = Build::new("mpv", VERSION, &["ffmpeg", "placebo", "drm", "display-info"]);
    const PORTABLE: &str = "TINYSTREAM_DESKTOP_STATIC_COMPRESSION";
    println!("cargo::rerun-if-env-changed={PORTABLE}");
    let static_compression = env::var_os(PORTABLE).is_some_and(|value| value == "1");

    // Only what the app uses: libmpv's render API on OpenGL through EGL, VA-API (with a DRM render
    // node the app passes in, so it works on Wayland, X11 and offscreen alike) and NVDEC, and the
    // PipeWire (loaded at runtime) and ALSA outputs. No windows of its own, scripting or discs, and no libass: text
    // subtitles are rustyass's.
    let options = [
        "--default-library=static",
        "--auto-features=disabled",
        "-Dlibmpv=true",
        "-Dcplayer=false",
        "-Dgpl=true",
        "-Dbuild-date=false",
        "-Dlua=disabled",
        "-Dlibass=disabled",
        "-Dgl=enabled",
        "-Dplain-gl=enabled",
        "-Degl=enabled",
        "-Ddrm=enabled",
        "-Dvaapi=enabled",
        "-Dvaapi-drm=enabled",
        "-Dcuda-hwaccel=enabled",
        "-Dcuda-interop=enabled",
        "-Dpipewire=enabled",
        "-Dalsa=enabled",
        "-Diconv=enabled",
        "-Dzlib=enabled",
        "-Dvector=enabled",
    ];

    let patches = ["patches/no-libass.patch", "patches/optional-pipewire.patch"];
    let url = "https://github.com/mpv-player/mpv.git";
    let tag = format!("v{VERSION}");

    for patch in patches {
        println!("cargo::rerun-if-changed={patch}");
    }

    let applied = patches.map(|patch| fs::read_to_string(patch).unwrap()).concat();

    b.once(&format!("{} {applied} {PORTABLE}={static_compression}", options.join(" ")), |b| {
        b.git(url, &tag);

        for patch in patches {
            b.exec(b.cmd("git").args(["apply", "--whitespace=nowarn"]).arg(fs::canonicalize(patch).unwrap()));
        }

        b.meson(&options);
        if static_compression {
            copy_compression_archives(&b.prefix.join("lib"));
        }
    });

    b.export("include", b.prefix.join("include"));
    b.licenses(&format!("{url} ({tag})"), &["Copyright", "LICENSE.GPL"]);
}

fn copy_compression_archives(dest: &Path) {
    // pkg-config links archives in the native prefix statically, while system libraries use their sonames.
    for name in ["libz.a", "libbz2.a", "liblzma.a"] {
        let output = Command::new("cc").arg(format!("-print-file-name={name}")).output().expect("run cc");
        let path = String::from_utf8(output.stdout).expect("UTF-8 archive path");
        let path = Path::new(path.trim());
        assert!(output.status.success() && path.is_file(), "can't find the system's {name}");
        fs::copy(path, dest.join(name)).unwrap_or_else(|e| panic!("copying {name}: {e}"));
    }
}
