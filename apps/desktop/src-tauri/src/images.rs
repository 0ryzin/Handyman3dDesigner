//! Product photos. A photo is only ever read from a file the owner picked on this computer.
//! It is decoded, shrunk, re-encoded as JPEG and stored under a content-derived name, so a
//! stored name can never point outside the images folder and the same photo is stored once.

use crate::catalogue::valid_image_name;
use base64::Engine;
use image::{imageops::FilterType, DynamicImage, ImageFormat, Rgba, RgbaImage};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const MAX_SOURCE_BYTES: u64 = 25 * 1024 * 1024;
const MAX_SIDE: u32 = 1000;

pub fn images_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("images")
}

/// Reads the picked file, shrinks it and stores it. Returns the stored file name.
pub fn import_image(src: &Path, images_dir: &Path) -> Result<String, String> {
    let meta =
        std::fs::metadata(src).map_err(|_| "That photo file could not be opened.".to_string())?;
    if !meta.is_file() {
        return Err("That is not a photo file.".into());
    }
    if meta.len() > MAX_SOURCE_BYTES {
        return Err("That photo is larger than 25 MB. Please choose a smaller one.".into());
    }
    let bytes = std::fs::read(src).map_err(|_| "That photo file could not be read.".to_string())?;
    store_bytes(&bytes, images_dir)
}

pub fn store_bytes(bytes: &[u8], images_dir: &Path) -> Result<String, String> {
    let guessed = image::guess_format(bytes).map_err(|_| {
        "That file is not a photo this app can read. Use a JPG, PNG or WebP picture.".to_string()
    })?;
    if !matches!(
        guessed,
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP
    ) {
        return Err("Only JPG, PNG and WebP photos are supported.".into());
    }
    let img = image::load_from_memory_with_format(bytes, guessed)
        .map_err(|_| "That photo is damaged or not a supported picture.".to_string())?;
    let img = if img.width().max(img.height()) > MAX_SIDE {
        img.resize(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3)
    } else {
        img
    };
    // Flatten any transparency onto white; JPEG has no alpha channel.
    let rgba = img.to_rgba8();
    let mut flat = RgbaImage::from_pixel(rgba.width(), rgba.height(), Rgba([255, 255, 255, 255]));
    image::imageops::overlay(&mut flat, &rgba, 0, 0);
    let rgb = DynamicImage::ImageRgba8(flat).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&rgb)
        .map_err(|e| format!("The photo could not be prepared: {e}"))?;
    let digest = Sha256::digest(&out);
    let name = format!(
        "{}.jpg",
        digest[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    std::fs::create_dir_all(images_dir).map_err(|e| e.to_string())?;
    let target = images_dir.join(&name);
    if !target.exists() {
        std::fs::write(&target, &out).map_err(|e| format!("The photo could not be saved: {e}"))?;
    }
    Ok(name)
}

/// The photo as a `data:` URL for display, or an empty string when it is missing.
pub fn read_data_url(images_dir: &Path, name: &str) -> Result<String, String> {
    if !valid_image_name(name) {
        return Err("Invalid photo name.".into());
    }
    match std::fs::read(images_dir.join(name)) {
        Ok(b) => Ok(format!(
            "data:image/jpeg;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(b)
        )),
        Err(_) => Ok(String::new()),
    }
}

/// Deletes stored photos that no product or basket line refers to any more.
pub fn remove_unused(images_dir: &Path, referenced: &std::collections::HashSet<String>) -> usize {
    let Ok(rd) = std::fs::read_dir(images_dir) else {
        return 0;
    };
    let mut n = 0;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if valid_image_name(&name)
            && !referenced.contains(&name)
            && std::fs::remove_file(e.path()).is_ok()
        {
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(w: u32, h: u32, alpha: u8) -> Vec<u8> {
        let img = RgbaImage::from_pixel(w, h, Rgba([200, 30, 30, alpha]));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Png)
            .expect("encode");
        out
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("h3d-img-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn stores_shrinks_and_dedupes() {
        let dir = tmp("a");
        let name = store_bytes(&png_bytes(3000, 1500, 255), &dir).expect("store");
        assert!(valid_image_name(&name), "{name}");
        let img = image::open(dir.join(&name)).expect("reopen");
        assert_eq!((img.width(), img.height()), (1000, 500));
        assert_eq!(
            store_bytes(&png_bytes(3000, 1500, 255), &dir).expect("again"),
            name
        );
        assert_eq!(std::fs::read_dir(&dir).expect("dir").count(), 1);
        assert!(read_data_url(&dir, &name)
            .expect("url")
            .starts_with("data:image/jpeg;base64,"));
        assert_eq!(
            read_data_url(&dir, "0123456789abcdef.jpg").expect("missing"),
            ""
        );
        assert!(read_data_url(&dir, "../x").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn transparency_becomes_white_and_small_images_are_kept() {
        let dir = tmp("b");
        let name = store_bytes(&png_bytes(40, 30, 0), &dir).expect("store");
        let img = image::open(dir.join(&name)).expect("open").to_rgb8();
        assert_eq!((img.width(), img.height()), (40, 30));
        let p = img.get_pixel(5, 5);
        assert!(p[0] > 245 && p[1] > 245 && p[2] > 245, "{p:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_non_photos() {
        let dir = tmp("c");
        assert!(store_bytes(b"not an image at all", &dir).is_err());
        assert!(store_bytes(b"GIF89a\x01\x00\x01\x00\x00\x00\x00;", &dir).is_err());
        assert!(import_image(&dir.join("missing.png"), &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unused_photos_are_cleaned() {
        let dir = tmp("d");
        let a = store_bytes(&png_bytes(10, 10, 255), &dir).expect("a");
        let b = store_bytes(&png_bytes(11, 10, 255), &dir).expect("b");
        let keep: std::collections::HashSet<String> = [a.clone()].into();
        assert_eq!(remove_unused(&dir, &keep), 1);
        assert!(dir.join(&a).exists() && !dir.join(&b).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
