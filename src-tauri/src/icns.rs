use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, GenericImageView, ImageEncoder, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Cursor;
use std::path::Path;
use thiserror::Error;

const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Error)]
pub enum IcnsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image decode/encode error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Invalid .icns file: {0}")]
    InvalidFormat(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageToneInfo {
    pub width: u32,
    pub height: u32,
    pub hex_rgb: String,
    pub bgr0: [u8; 4],
    pub is_light: bool,
}

/// Extract the largest embedded PNG payload from an OpenCore/Apple `.icns` file.
pub fn extract_largest_png_from_icns(path: &Path) -> Result<Vec<u8>, IcnsError> {
    let data = fs::read(path)?;
    if data.len() < 8 || &data[0..4] != b"icns" {
        return Err(IcnsError::InvalidFormat("Missing 'icns' header".into()));
    }
    let mut pos = 8usize;
    let mut best: Option<(u64, Vec<u8>)> = None;

    while pos + 8 <= data.len() {
        let _tag = &data[pos..pos + 4];
        let chunk_len = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        if chunk_len < 8 || pos + chunk_len > data.len() {
            break;
        }
        let payload = &data[pos + 8..pos + chunk_len];
        if payload.len() >= 24 && &payload[0..8] == PNG_MAGIC {
            let w = u32::from_be_bytes([payload[16], payload[17], payload[18], payload[19]]) as u64;
            let h = u32::from_be_bytes([payload[20], payload[21], payload[22], payload[23]]) as u64;
            let area = w * h;
            let replace = match &best {
                None => true,
                Some((best_area, _)) => area > *best_area,
            };
            if replace {
                best = Some((area, payload.to_vec()));
            }
        }
        pos += chunk_len;
    }

    best.map(|(_, bytes)| bytes)
        .ok_or_else(|| IcnsError::InvalidFormat("No embedded PNG chunk found in .icns".into()))
}

/// Pack 1x (`ic07`) and 2x (`ic13`) PNG payloads into OpenCore OpenCanopy `.icns` binary format.
pub fn pack_icns(png_1x: &[u8], png_2x: &[u8]) -> Vec<u8> {
    let c1_len = (8 + png_1x.len()) as u32;
    let c2_len = (8 + png_2x.len()) as u32;
    let total_len = 8 + c1_len + c2_len;
    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(b"icns");
    out.extend_from_slice(&total_len.to_be_bytes());
    out.extend_from_slice(b"ic07");
    out.extend_from_slice(&c1_len.to_be_bytes());
    out.extend_from_slice(png_1x);
    out.extend_from_slice(b"ic13");
    out.extend_from_slice(&c2_len.to_be_bytes());
    out.extend_from_slice(png_2x);
    out
}

/// Load either an `.icns` file or a standard image (`.png`, `.jpg`, `.jpeg`, `.webp`).
pub fn load_any_image(path: &Path) -> Result<DynamicImage, IcnsError> {
    let is_icns = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("icns"))
        .unwrap_or(false);

    if is_icns {
        let png = extract_largest_png_from_icns(path)?;
        Ok(image::load_from_memory(&png)?)
    } else {
        Ok(image::open(path)?)
    }
}

/// Sample top-left / border pixels to determine OpenCanopy light vs dark background tone.
pub fn sample_image_tone(img: &DynamicImage) -> ImageToneInfo {
    let (w, h) = img.dimensions();
    let rgba = img.to_rgba8();

    // Sample top-left 16x16 patch (matches OpenCanopy's light/dark heuristic) + upper-center band
    let sx_max = w.min(16).max(1);
    let sy_max = h.min(16).max(1);
    let mut r_sum: u64 = 0;
    let mut g_sum: u64 = 0;
    let mut b_sum: u64 = 0;
    let mut count: u64 = 0;

    for y in 0..sy_max {
        for x in 0..sx_max {
            let p = rgba.get_pixel(x, y);
            r_sum += p[0] as u64;
            g_sum += p[1] as u64;
            b_sum += p[2] as u64;
            count += 1;
        }
    }

    // Also evaluate center label zone (y around 55%..65%) for accurate light/dark decision
    let mut center_luma_sum: f64 = 0.0;
    let mut center_count: u64 = 0;
    let cy0 = (h as f64 * 0.55) as u32;
    let cy1 = ((h as f64 * 0.65) as u32).min(h);
    let cx0 = (w as f64 * 0.25) as u32;
    let cx1 = ((w as f64 * 0.75) as u32).min(w);
    let step_x = ((cx1 - cx0) / 16).max(1);
    let step_y = ((cy1 - cy0) / 8).max(1);
    let mut y = cy0;
    while y < cy1 {
        let mut x = cx0;
        while x < cx1 {
            let p = rgba.get_pixel(x, y);
            let l = (0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64) / 255.0;
            center_luma_sum += l;
            center_count += 1;
            x += step_x;
        }
        y += step_y;
    }

    let r = (r_sum / count.max(1)) as u8;
    let g = (g_sum / count.max(1)) as u8;
    let b = (b_sum / count.max(1)) as u8;

    let corner_luma = (0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64) / 255.0;
    let center_luma = if center_count > 0 {
        center_luma_sum / center_count as f64
    } else {
        corner_luma
    };
    let is_light = (corner_luma * 0.4 + center_luma * 0.6) >= 0.54;

    let bgr0 = if is_light {
        [b, g, r, 0x00]
    } else {
        [0x00, 0x00, 0x00, 0x00]
    };

    ImageToneInfo {
        width: w,
        height: h,
        hex_rgb: format!("#{:02X}{:02X}{:02X}", r, g, b),
        bgr0,
        is_light,
    }
}

pub fn sample_path_tone(path: &Path) -> Result<ImageToneInfo, IcnsError> {
    let img = load_any_image(path)?;
    Ok(sample_image_tone(&img))
}

/// Encode a preview thumbnail as a `data:image/jpeg;base64,...` data URL.
pub fn render_preview_data_url(path: &Path, max_width: u32) -> Result<String, IcnsError> {
    let img = load_any_image(path)?;
    let (w, h) = img.dimensions();
    let resized = if w > max_width {
        let new_h = ((h as f64) * (max_width as f64 / w as f64)).round().max(1.0) as u32;
        img.resize_exact(max_width, new_h, FilterType::Triangle)
    } else {
        img
    };
    let rgb = resized.to_rgb8();
    let mut buf = Cursor::new(Vec::new());
    let mut enc = JpegEncoder::new_with_quality(&mut buf, 86);
    enc.encode_image(&rgb)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
    Ok(format!("data:image/jpeg;base64,{}", b64))
}

fn encode_png(img: &DynamicImage) -> Result<Vec<u8>, IcnsError> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = Vec::new();
    let encoder = PngEncoder::new(&mut out);
    encoder.write_image(rgba.as_raw(), w, h, ColorType::Rgba8.into())?;
    Ok(out)
}

fn fit_wallpaper(img: &DynamicImage, target_w: u32, target_h: u32, crop_mode: &str) -> DynamicImage {
    let (sw, sh) = img.dimensions();
    if sw == target_w && sh == target_h {
        return img.clone();
    }

    if crop_mode == "contain" {
        // Fit inside target without cropping, filling bars with sampled border color
        let scale = (target_w as f64 / sw as f64).min(target_h as f64 / sh as f64);
        let nw = ((sw as f64 * scale).round() as u32).clamp(1, target_w);
        let nh = ((sh as f64 * scale).round() as u32).clamp(1, target_h);
        let resized = img.resize_exact(nw, nh, FilterType::Lanczos3).to_rgba8();
        let corner = img.to_rgba8().get_pixel(0, 0).0;
        let mut canvas = RgbaImage::from_pixel(target_w, target_h, Rgba([corner[0], corner[1], corner[2], 255]));
        let ox = (target_w - nw) / 2;
        let oy = (target_h - nh) / 2;
        image::imageops::overlay(&mut canvas, &resized, ox as i64, oy as i64);
        DynamicImage::ImageRgba8(canvas)
    } else {
        // Default "cover": zero stretching, high-quality center-crop to exact aspect ratio
        let scale = (target_w as f64 / sw as f64).max(target_h as f64 / sh as f64);
        let nw = ((sw as f64 * scale).round() as u32).max(target_w);
        let nh = ((sh as f64 * scale).round() as u32).max(target_h);
        let resized = img.resize_exact(nw, nh, FilterType::Lanczos3);
        let cx = (nw - target_w) / 2;
        let cy = (nh - target_h) / 2;
        resized.crop_imm(cx, cy, target_w, target_h)
    }
}

/// Convert any PNG/JPG/WebP into an OpenCore OpenCanopy `Background.icns` (`ic07` 1x + `ic13` 2x)
/// plus a compact `preview.jpg` for instant gallery rendering.
pub fn build_wallpaper_icns(
    source_image: &Path,
    target_w: u32,
    target_h: u32,
    crop_mode: &str,
    dest_icns: &Path,
    dest_preview_jpg: &Path,
) -> Result<ImageToneInfo, IcnsError> {
    let src = load_any_image(source_image)?;
    let (w2, h2) = if target_w == 0 || target_h == 0 {
        src.dimensions()
    } else {
        (target_w, target_h)
    };

    let img_2x = fit_wallpaper(&src, w2, h2, crop_mode);
    let w1 = (w2 / 2).max(1);
    let h1 = (h2 / 2).max(1);
    let img_1x = img_2x.resize_exact(w1, h1, FilterType::Lanczos3);

    let png_1x = encode_png(&img_1x)?;
    let png_2x = encode_png(&img_2x)?;
    let icns_bytes = pack_icns(&png_1x, &png_2x);
    fs::write(dest_icns, icns_bytes)?;

    // Save crisp 1280px wide preview.jpg
    let pw = w2.min(1280);
    let ph = ((h2 as f64) * (pw as f64 / w2 as f64)).round().max(1.0) as u32;
    let prev = img_2x.resize_exact(pw, ph, FilterType::Triangle).to_rgb8();
    let mut prev_buf = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut prev_buf, 88).encode_image(&prev)?;
    fs::write(dest_preview_jpg, prev_buf.into_inner())?;

    Ok(sample_image_tone(&img_2x))
}
