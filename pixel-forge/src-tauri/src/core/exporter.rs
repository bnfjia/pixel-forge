use std::collections::HashMap;
use image::{ImageBuffer, Rgba};
use std::borrow::Cow;
use std::path::Path;

use crate::models::project::OutputFormat;

/// Sentinel color for GIF transparency — uses alpha=0 channel for transparency.
/// No longer relies on magenta, which could appear in pixel art.
const SENTINEL_TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

/// Export GIF
pub fn export_gif(
    frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>],
    frame_duration_ms: u32,
    output_path: &Path,
) -> anyhow::Result<()> {
    if frames.is_empty() {
        anyhow::bail!("No frames to export");
    }

    let (width, height) = frames[0].dimensions();

    let mut file = std::fs::File::create(output_path)?;
    let mut encoder = gif::Encoder::new(&mut file, width as u16, height as u16, &[])?;

    let frame_delay = (frame_duration_ms / 10).max(1).min(65535) as u16;

    // Collect all colors across all frames for better palette
    let all_colors = collect_all_colors(frames);
    let (palette, color_to_index) = build_optimal_palette(&all_colors, 256);

    for frame in frames {
        let mut gif_frame = gif::Frame::default();
        gif_frame.width = width as u16;
        gif_frame.height = height as u16;
        gif_frame.delay = frame_delay;

        let pixels = map_frame_to_indexed(frame, &color_to_index);
        gif_frame.palette = Some(palette.clone());
        gif_frame.buffer = Cow::Owned(pixels);
        gif_frame.transparent = Some(0);

        encoder.write_frame(&gif_frame)?;
    }

    Ok(())
}

/// Collect unique colors — samples from the first frame plus any frames that differ
/// significantly from it (checks first pixel of each frame for quick detection)
fn collect_all_colors(frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>]) -> Vec<[u8; 4]> {
    let mut colors = std::collections::HashSet::new();
    // Always include first frame fully
    for pixel in frames[0].pixels() {
        colors.insert(pixel.0);
    }
    // Sample remaining frames (every 4th pixel for speed)
    for frame in frames.iter().skip(1) {
        for (i, pixel) in frame.pixels().enumerate() {
            if i % 4 == 0 {
                colors.insert(pixel.0);
            }
        }
    }
    colors.into_iter().collect()
}

/// Build an optimal palette using median-cut quantization
fn build_optimal_palette(colors: &[[u8; 4]], max_colors: usize) -> (Vec<u8>, HashMap<[u8; 4], u8>) {
    // Index 0 = transparent color (black with alpha=0, never rendered)
    let mut palette = vec![[0u8, 0u8, 0u8, 0u8]];
    let mut color_to_index: HashMap<[u8; 4], u8> = HashMap::new();
    color_to_index.insert(SENTINEL_TRANSPARENT, 0);

    // Separate transparent and opaque colors
    let opaque_colors: Vec<[u8; 4]> = colors.iter()
        .filter(|c| c[3] > 0 && !is_sentinel_color(c))
        .copied()
        .collect();

    if opaque_colors.is_empty() {
        let mut palette_bytes = vec![0u8; 768];
        // Index 0 = sentinel magenta
        palette_bytes[0] = 255;
        palette_bytes[1] = 0;
        palette_bytes[2] = 255;
        return (palette_bytes, color_to_index);
    }

    // Quantize if needed
    let final_colors = if opaque_colors.len() <= max_colors - 1 {
        opaque_colors
    } else {
        quantize_colors(&opaque_colors, max_colors - 1)
    };

    for color in final_colors {
        if palette.len() >= 256 {
            break;
        }
        let idx = palette.len() as u8;
        palette.push(color);
        color_to_index.insert(color, idx);
    }

    // Convert to GIF palette format (RGB only, must be power of 2)
    // GIF requires palette size to be 2^n (2, 4, 8, ..., 256)
    let palette_count = palette.len();
    let palette_size = palette_count.next_power_of_two().min(256);
    let mut palette_bytes = vec![0u8; palette_size * 3];
    for (idx, color) in palette.iter().enumerate() {
        if idx >= 256 {
            break;
        }
        palette_bytes[idx * 3] = color[0];
        palette_bytes[idx * 3 + 1] = color[1];
        palette_bytes[idx * 3 + 2] = color[2];
    }

    (palette_bytes, color_to_index)
}

fn map_frame_to_indexed(
    img: &ImageBuffer<Rgba<u8>, Vec<u8>>,
    color_to_index: &HashMap<[u8; 4], u8>,
) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((img.width() * img.height()) as usize);

    for pixel in img.pixels() {
        if pixel[3] == 0 || is_sentinel_color(&pixel.0) {
            pixels.push(0); // Transparent -> sentinel index
        } else {
            // Exact match first
            if let Some(&idx) = color_to_index.get(&pixel.0) {
                pixels.push(idx);
            } else {
                // Find nearest color
                let idx = find_nearest_color(pixel.0, color_to_index);
                pixels.push(idx);
            }
        }
    }

    pixels
}

fn is_sentinel_color(color: &[u8; 4]) -> bool {
    color[3] == 0
}

fn find_nearest_color(color: [u8; 4], color_to_index: &HashMap<[u8; 4], u8>) -> u8 {
    let mut best_idx = 1u8;
    let mut best_dist = u32::MAX;

    for (&palette_color, &idx) in color_to_index {
        if idx == 0 {
            continue; // Skip transparent
        }
        let dist = color_distance_sq(color, palette_color);
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx;
            if dist == 0 {
                break;
            }
        }
    }

    best_idx
}

fn color_distance_sq(a: [u8; 4], b: [u8; 4]) -> u32 {
    // Weighted color distance for better perceptual matching
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    // Human eyes are more sensitive to green
    (2 * dr * dr + 4 * dg * dg + 3 * db * db) as u32
}

fn quantize_colors(colors: &[[u8; 4]], target: usize) -> Vec<[u8; 4]> {
    if colors.len() <= target {
        return colors.to_vec();
    }

    let buckets = median_cut_recursive(colors, target);
    buckets.into_iter().map(|bucket| {
        let n = bucket.len() as u64;
        [
            (bucket.iter().map(|c| c[0] as u64).sum::<u64>() / n) as u8,
            (bucket.iter().map(|c| c[1] as u64).sum::<u64>() / n) as u8,
            (bucket.iter().map(|c| c[2] as u64).sum::<u64>() / n) as u8,
            255,
        ]
    }).collect()
}

fn median_cut_recursive(colors: &[[u8; 4]], target: usize) -> Vec<Vec<[u8; 4]>> {
    if colors.len() <= 1 || target <= 1 {
        return vec![colors.to_vec()];
    }

    // Find channel with greatest range
    let (min_r, max_r) = colors.iter().map(|c| c[0]).fold((255u8, 0u8), |(min, max), v| (min.min(v), max.max(v)));
    let (min_g, max_g) = colors.iter().map(|c| c[1]).fold((255u8, 0u8), |(min, max), v| (min.min(v), max.max(v)));
    let (min_b, max_b) = colors.iter().map(|c| c[2]).fold((255u8, 0u8), |(min, max), v| (min.min(v), max.max(v)));

    let range_r = (max_r as u32).saturating_sub(min_r as u32);
    let range_g = (max_g as u32).saturating_sub(min_g as u32);
    let range_b = (max_b as u32).saturating_sub(min_b as u32);

    let sort_channel = if range_r >= range_g && range_r >= range_b { 0 }
    else if range_g >= range_b { 1 }
    else { 2 };

    let mut sorted = colors.to_vec();
    sorted.sort_by_key(|c| c[sort_channel]);

    let mid = sorted.len() / 2;
    let left = &sorted[..mid];
    let right = &sorted[mid..];

    let mut result = Vec::new();
    result.extend(median_cut_recursive(left, target / 2));
    result.extend(median_cut_recursive(right, target - target / 2));
    result
}

/// 导出APNG
pub fn export_apng(
    frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>],
    frame_duration_ms: u32,
    output_path: &Path,
) -> anyhow::Result<()> {
    if frames.is_empty() {
        anyhow::bail!("No frames to export");
    }

    // Guard against overflow: u16 max for delay numerator
    let delay_numerator = (frame_duration_ms as u32).min(65535) as u16;

    let file = std::fs::File::create(output_path)?;
    let mut encoder = png::Encoder::new(file, frames[0].width(), frames[0].height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(frames.len() as u32, 0)?;

    let mut writer = encoder.write_header()?;

    for frame in frames {
        writer.set_frame_delay(delay_numerator, 1000)?;
        let raw: Vec<u8> = frame.as_raw().clone();
        writer.write_image_data(&raw)?;
    }

    Ok(())
}

/// 根据输出格式导出
pub fn export(
    frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>],
    frame_duration_ms: u32,
    output_path: &Path,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match format {
        OutputFormat::Gif => export_gif(frames, frame_duration_ms, output_path),
        OutputFormat::Apng => export_apng(frames, frame_duration_ms, output_path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_frame(w: u32, h: u32, r: u8, g: u8, b: u8, a: u8) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        ImageBuffer::from_pixel(w, h, Rgba([r, g, b, a]))
    }

    #[test]
    fn test_is_sentinel_color_transparent() {
        assert!(is_sentinel_color(&[0, 0, 0, 0])); // alpha=0 = transparent
    }

    #[test]
    fn test_is_sentinel_color_opaque() {
        assert!(!is_sentinel_color(&[255, 0, 255, 255])); // magenta but opaque = NOT sentinel
    }

    #[test]
    fn test_color_distance_sq_same() {
        assert_eq!(color_distance_sq([100, 100, 100, 255], [100, 100, 100, 255]), 0);
    }

    #[test]
    fn test_color_distance_sq_weighted() {
        // Green differences should be weighted more (4x) than red (2x) or blue (3x)
        let dist_green = color_distance_sq([0, 100, 0, 255], [0, 200, 0, 255]);
        let dist_red = color_distance_sq([100, 0, 0, 255], [200, 0, 0, 255]);
        assert!(dist_green > dist_red); // 4*10000 > 2*10000
    }

    #[test]
    fn test_collect_all_colors() {
        let f1 = make_frame(2, 2, 255, 0, 0, 255);
        let f2 = make_frame(2, 2, 0, 255, 0, 255);
        let colors = collect_all_colors(&[f1, f2]);
        // Should contain both red and green opaque colors
        assert!(colors.iter().any(|c| c[0] == 255 && c[1] == 0 && c[3] > 0));
        assert!(colors.iter().any(|c| c[1] == 255 && c[0] == 0 && c[3] > 0));
    }

    #[test]
    fn test_quantize_colors_no_quantization_needed() {
        let colors: Vec<[u8; 4]> = vec![[255, 0, 0, 255], [0, 255, 0, 255]];
        let result = quantize_colors(&colors, 10);
        assert_eq!(result.len(), 2); // No quantization needed
    }

    #[test]
    fn test_export_gif_creates_file() {
        let frames = vec![make_frame(4, 4, 255, 0, 0, 255)];
        let dir = std::env::temp_dir().join("pixel-forge-test-gif");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.gif");
        let result = export_gif(&frames, 100, &path);
        assert!(result.is_ok());
        assert!(path.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_export_apng_creates_file() {
        let frames = vec![make_frame(4, 4, 255, 0, 0, 255)];
        let dir = std::env::temp_dir().join("pixel-forge-test-apng");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.png");
        let result = export_apng(&frames, 100, &path);
        assert!(result.is_ok());
        assert!(path.exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
