// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::burn::Bitmaps;

#[derive(Serialize)]
struct Index<'a> {
    images: &'a str,
    cues: Vec<Cue>,
}

#[derive(Serialize)]
struct Cue {
    from: f64,
    to: Option<f64>,
    width: i32,
    height: i32,
    pictures: Vec<Picture>,
}

#[derive(Serialize)]
struct Picture {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    offset: u64,
    length: u64,
}

pub(super) struct Track {
    dir: PathBuf,
    stream: usize,
    images: String,
}

impl Track {
    pub(super) fn new(cache: &Path, video: &Path, id: &str) -> anyhow::Result<Self> {
        let stream = id.strip_prefix('s').and_then(|n| n.parse().ok()).context("bad subtitle track")?;
        let meta = fs::metadata(video)?;
        let modified = meta.modified().ok();
        let key = Sha256::digest(format!("{}\0{}\0{modified:?}\0{stream}", video.display(), meta.len()));
        let key = hex::encode(&key[..12]);
        Ok(Self { dir: cache.join("bitmap-subtitles-v1").join(&key), stream, images: format!("{key}.bin") })
    }

    pub(super) fn file(&self, asset: &str) -> Option<PathBuf> {
        (asset == "index.json" || asset == self.images).then(|| self.dir.join(asset))
    }

    pub(super) fn extract(&self, video: &Path, size: (i32, i32)) -> anyhow::Result<()> {
        let parent = self.dir.parent().unwrap();
        fs::create_dir_all(parent)?;
        let tmp = parent.join(format!(".part-{:016x}", rand::random::<u64>()));
        fs::create_dir(&tmp)?;

        let result = self.write(video, size, &tmp).and_then(|()| {
            if let Err(err) = fs::rename(&tmp, &self.dir)
                && !self.dir.join("index.json").is_file()
            {
                return Err(err.into());
            }
            Ok(())
        });
        if tmp.exists() {
            let _ = fs::remove_dir_all(tmp);
        }
        result
    }

    fn write(&self, video: &Path, size: (i32, i32), dir: &Path) -> anyhow::Result<()> {
        let mut images = BufWriter::new(File::create(dir.join(&self.images))?);
        let mut offset = 0;
        let mut encoded = Vec::new();
        let mut cues = Vec::new();

        // Store each rectangle as a PNG and let clients fetch just the byte ranges they need.
        Bitmaps::read_cues(video, self.stream, None, size, 0.0, f64::INFINITY, |cue| {
            let mut pictures = Vec::with_capacity(cue.pictures.len());
            for p in cue.pictures {
                encoded.clear();
                PngEncoder::new(&mut encoded).write_image(&p.rgba, p.w as u32, p.h as u32, ExtendedColorType::Rgba8)?;
                let length = encoded.len() as u64;
                images.write_all(&encoded)?;
                pictures.push(Picture { x: p.x, y: p.y, width: p.w, height: p.h, offset, length });
                offset += length;
            }
            let (width, height) = cue.size;
            cues.push(Cue { from: cue.from, to: cue.to.is_finite().then_some(cue.to), width, height, pictures });
            Ok(())
        })?;
        images.flush()?;
        cues.sort_by(|a, b| a.from.total_cmp(&b.from));
        let mut index = BufWriter::new(File::create(dir.join("index.json"))?);
        serde_json::to_writer(&mut index, &Index { images: &self.images, cues })?;
        index.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn pgs_clear_packet_ends_cue_and_index_points_to_png() {
        let dir = std::env::temp_dir().join(format!("tinystream-pgs-{:016x}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        let video = dir.join("test.sup");

        // One 2 × 1 object at (10, 20) on a 640 × 360 PGS canvas, then an empty display set.
        let mut sup = Vec::new();
        let mut packet = |ms: u32, kind: u8, data: &[u8]| {
            sup.extend_from_slice(b"PG");
            sup.extend_from_slice(&(ms * 90).to_be_bytes());
            sup.extend_from_slice(&(ms * 90).to_be_bytes());
            sup.push(kind);
            sup.extend_from_slice(&(data.len() as u16).to_be_bytes());
            sup.extend_from_slice(data);
        };
        packet(750, 0x16, &[2, 128, 1, 104, 16, 0, 0, 128, 0, 0, 1, 0, 0, 0, 0, 0, 10, 0, 20]);
        packet(750, 0x17, &[1, 0, 0, 0, 0, 0, 2, 128, 1, 104]);
        packet(750, 0x14, &[0, 0, 1, 235, 128, 128, 255]);
        packet(750, 0x15, &[0, 0, 0, 192, 0, 0, 8, 0, 2, 0, 1, 1, 1, 0, 0]);
        packet(750, 0x80, &[]);
        packet(2100, 0x16, &[2, 128, 1, 104, 16, 0, 1, 0, 0, 0, 0]);
        packet(2100, 0x80, &[]);
        fs::write(&video, sup).unwrap();

        let track = Track::new(&dir, &video, "s0").unwrap();
        track.extract(&video, (640, 360)).unwrap();
        let index: Value = serde_json::from_slice(&fs::read(track.file("index.json").unwrap()).unwrap()).unwrap();
        let data = fs::read(track.file(index["images"].as_str().unwrap()).unwrap()).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        let cues = index["cues"].as_array().unwrap();
        assert_eq!(cues.len(), 1);
        let cue = &cues[0];
        assert_eq!((cue["from"].as_f64().unwrap(), cue["to"].as_f64().unwrap()), (0.75, 2.1));
        let picture = &cue["pictures"][0];
        assert_eq!((picture["x"].as_i64().unwrap(), picture["y"].as_i64().unwrap()), (10, 20));
        let offset = picture["offset"].as_u64().unwrap() as usize;
        let end = offset + picture["length"].as_u64().unwrap() as usize;
        let png = image::load_from_memory(&data[offset..end]).unwrap().to_rgba8();
        assert_eq!(png.dimensions(), (2, 1));
        assert_eq!(png.get_pixel(0, 0)[3], 255);
    }
}
