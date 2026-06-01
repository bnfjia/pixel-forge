use image::{ImageBuffer, Rgba};
use rayon::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;

use crate::models::asset::Asset;
use crate::models::timeline::{BlendMode, Layer, Timeline};

/// Compose a single frame from all layers
pub fn compose_frame(
    layers: &[&Layer],
    assets: &HashMap<Uuid, Asset>,
    frame_index: usize,
    canvas_width: u32,
    canvas_height: u32,
) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut canvas: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(canvas_width, canvas_height, Rgba([0, 0, 0, 0]));

    for layer in layers {
        if !layer.is_visible_at_frame(frame_index) {
            continue;
        }

        let asset = match assets.get(&layer.id) {
            Some(a) => a,
            None => continue,
        };

        let frame_idx = if asset.frames.len() == 1 {
            0
        } else {
            frame_index % asset.frames.len()
        };

        if frame_idx >= asset.frames.len() {
            continue;
        }

        let frame = &asset.frames[frame_idx];
        let opacity = layer.opacity_at_frame(frame_index);

        blend_image_onto(&mut canvas, frame, layer.offset_x, layer.offset_y, opacity, layer.blend_mode);
    }

    canvas
}

/// Blend source image onto the destination canvas
fn blend_image_onto(
    canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    source: &image::DynamicImage,
    offset_x: i32,
    offset_y: i32,
    opacity: f32,
    blend_mode: BlendMode,
) {
    let src_rgba = source.to_rgba8();
    let (canvas_w, canvas_h) = canvas.dimensions();

    for (sx, sy, src_color) in src_rgba.enumerate_pixels() {
        let dx = offset_x + sx as i32;
        let dy = offset_y + sy as i32;

        if dx < 0 || dx >= canvas_w as i32 || dy < 0 || dy >= canvas_h as i32 {
            continue;
        }

        let src_a = (src_color[3] as f32 / 255.0) * opacity;
        if src_a < 0.001 {
            continue;
        }

        let dx_u = dx as u32;
        let dy_u = dy as u32;
        let dst_color = canvas.get_pixel(dx_u, dy_u);

        let blended = blend_pixels(
            [src_color[0], src_color[1], src_color[2]],
            [dst_color[0], dst_color[1], dst_color[2]],
            blend_mode,
        );

        let dst_a = dst_color[3] as f32 / 255.0;
        let out_a = src_a + (1.0 - src_a) * dst_a;

        let out_r = if out_a > 0.0 {
            (blended[0] as f32 * src_a + dst_color[0] as f32 * (1.0 - src_a) * dst_a) / out_a
        } else {
            0.0
        }.clamp(0.0, 255.0);
        let out_g = if out_a > 0.0 {
            (blended[1] as f32 * src_a + dst_color[1] as f32 * (1.0 - src_a) * dst_a) / out_a
        } else {
            0.0
        }.clamp(0.0, 255.0);
        let out_b = if out_a > 0.0 {
            (blended[2] as f32 * src_a + dst_color[2] as f32 * (1.0 - src_a) * dst_a) / out_a
        } else {
            0.0
        }.clamp(0.0, 255.0);

        canvas.put_pixel(
            dx_u,
            dy_u,
            Rgba([
                out_r as u8,
                out_g as u8,
                out_b as u8,
                (out_a * 255.0).clamp(0.0, 255.0) as u8,
            ]),
        );
    }
}

fn blend_pixels(src: [u8; 3], dst: [u8; 3], mode: BlendMode) -> [u8; 3] {
    match mode {
        BlendMode::Normal => src,
        BlendMode::Multiply => [
            ((src[0] as f32 * dst[0] as f32) / 255.0) as u8,
            ((src[1] as f32 * dst[1] as f32) / 255.0) as u8,
            ((src[2] as f32 * dst[2] as f32) / 255.0) as u8,
        ],
        BlendMode::Screen => [
            (255.0 - (255.0 - src[0] as f32) * (255.0 - dst[0] as f32) / 255.0) as u8,
            (255.0 - (255.0 - src[1] as f32) * (255.0 - dst[1] as f32) / 255.0) as u8,
            (255.0 - (255.0 - src[2] as f32) * (255.0 - dst[2] as f32) / 255.0) as u8,
        ],
        BlendMode::Overlay => {
            let r = if dst[0] < 128 {
                2.0 * src[0] as f32 * dst[0] as f32 / 255.0
            } else {
                255.0 - 2.0 * (255.0 - src[0] as f32) * (255.0 - dst[0] as f32) / 255.0
            };
            let g = if dst[1] < 128 {
                2.0 * src[1] as f32 * dst[1] as f32 / 255.0
            } else {
                255.0 - 2.0 * (255.0 - src[1] as f32) * (255.0 - dst[1] as f32) / 255.0
            };
            let b = if dst[2] < 128 {
                2.0 * src[2] as f32 * dst[2] as f32 / 255.0
            } else {
                255.0 - 2.0 * (255.0 - src[2] as f32) * (255.0 - dst[2] as f32) / 255.0
            };
            [r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8]
        }
    }
}

/// Compose all frames (parallel via rayon)
pub fn compose_all_frames(
    timeline: &Timeline,
    assets: &HashMap<Uuid, Asset>,
    canvas_width: u32,
    canvas_height: u32,
) -> Vec<ImageBuffer<Rgba<u8>, Vec<u8>>> {
    let layer_refs: Vec<&Layer> = timeline.layers.iter().collect();
    (0..timeline.total_frames)
        .into_par_iter()
        .map(|i| compose_frame(&layer_refs, assets, i, canvas_width, canvas_height))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::asset::AssetType;
    use crate::models::timeline::Timeline;

    fn make_test_image(w: u32, h: u32, color: Rgba<u8>) -> image::DynamicImage {
        image::DynamicImage::ImageRgba8(ImageBuffer::from_pixel(w, h, color))
    }

    #[test]
    fn test_compose_empty_timeline() {
        let timeline = Timeline::new(4, 100);
        let assets = HashMap::new();
        let frames = compose_all_frames(&timeline, &assets, 10, 10);
        assert_eq!(frames.len(), 4);
        // All pixels should be transparent
        for frame in &frames {
            for pixel in frame.pixels() {
                assert_eq!(pixel[3], 0);
            }
        }
    }

    #[test]
    fn test_compose_single_layer() {
        let mut timeline = Timeline::new(1, 100);
        let mut layer = crate::models::timeline::Layer::new("test".into(), AssetType::Background);
        layer.visible = true;
        layer.visible_per_frame = vec![true];
        layer.opacity_per_frame = vec![1.0];

        let mut asset = Asset::new("bg".into(), AssetType::Background);
        asset.frames = vec![make_test_image(10, 10, Rgba([255, 0, 0, 255]))];
        let asset_id = asset.id;
        layer.id = asset_id;

        let mut assets = HashMap::new();
        assets.insert(asset_id, asset);
        timeline.add_layer(layer);

        let frames = compose_all_frames(&timeline, &assets, 10, 10);
        assert_eq!(frames.len(), 1);
        // Center pixel should be red
        let center = frames[0].get_pixel(5, 5);
        assert_eq!(center[0], 255);
    }

    #[test]
    fn test_blend_normal() {
        let src = [255u8, 0, 0];
        let dst = [0, 255, 0];
        let result = blend_pixels(src, dst, BlendMode::Normal);
        assert_eq!(result, src); // Normal mode returns source
    }

    #[test]
    fn test_blend_multiply() {
        let src = [255u8, 128, 0];
        let dst = [128u8, 255, 0];
        let result = blend_pixels(src, dst, BlendMode::Multiply);
        // 255*128/255 = 128, 128*255/255 = 128
        assert_eq!(result[0], 128);
        assert_eq!(result[1], 128);
    }
}