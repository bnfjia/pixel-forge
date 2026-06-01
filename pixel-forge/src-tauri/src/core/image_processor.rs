use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};

use crate::models::asset::Anchor;

/// 采样四角像素，推测背景色
fn detect_background_color(img: &DynamicImage, sample_size: u32) -> Rgba<u8> {
    let (w, h) = (img.width(), img.height());
    let sample = sample_size.min(w).min(h);

    let mut r_sum: u64 = 0;
    let mut g_sum: u64 = 0;
    let mut b_sum: u64 = 0;
    let mut a_sum: u64 = 0;
    let mut count: u64 = 0;

    // 采样四角区域
    let corners = [
        (0, 0),
        (w.saturating_sub(sample), 0),
        (0, h.saturating_sub(sample)),
        (w.saturating_sub(sample), h.saturating_sub(sample)),
    ];

    for (cx, cy) in corners {
        for x in cx..cx + sample {
            for y in cy..cy + sample {
                let pixel: Rgba<u8> = img.get_pixel(x, y);
                r_sum += pixel[0] as u64;
                g_sum += pixel[1] as u64;
                b_sum += pixel[2] as u64;
                a_sum += pixel[3] as u64;
                count += 1;
            }
        }
    }

    if count == 0 {
        return Rgba([255, 255, 255, 255]);
    }

    Rgba([
        (r_sum / count) as u8,
        (g_sum / count) as u8,
        (b_sum / count) as u8,
        (a_sum / count) as u8,
    ])
}

/// 计算两个颜色的欧几里得距离（仅RGB，忽略alpha）
///
/// 去背景时不应将alpha差异计入距离，否则抗锯齿边缘的半透明像素
/// 会被误判为非背景色
fn color_distance(a: &Rgba<u8>, b: &Rgba<u8>) -> u32 {
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    ((dr * dr + dg * dg + db * db) as f64).sqrt() as u32
}

/// 去除背景
///
/// 基于颜色相似度的背景移除算法：
/// 1. 采样四角颜色，推测背景色
/// 2. 遍历像素，与背景色比较
/// 3. 差值小于阈值则设为透明
pub fn remove_background(img: &DynamicImage, threshold: u32) -> DynamicImage {
    let bg_color = detect_background_color(img, 5);
    let (w, h) = (img.width(), img.height());

    let mut result = img.to_rgba8();

    for y in 0..h {
        for x in 0..w {
            let pixel: Rgba<u8> = img.get_pixel(x, y);
            let dist = color_distance(&pixel, &bg_color);

            if dist < threshold {
                // 完全在阈值内 -> 完全透明
                result.put_pixel(x, y, Rgba([pixel[0], pixel[1], pixel[2], 0]));
            } else if dist < threshold * 2 {
                // 在过渡区 -> 按比例降低透明度
                let alpha = ((dist - threshold) as f32 / threshold as f32 * 255.0).min(255.0) as u8;
                result.put_pixel(x, y, Rgba([pixel[0], pixel[1], pixel[2], alpha]));
            }
        }
    }

    DynamicImage::ImageRgba8(result)
}

/// 自动裁剪：检测有效像素边界
///
/// 从四边向内扫描，找到第一个非透明像素
/// 返回 (x, y, width, height)
pub fn auto_crop(img: &DynamicImage) -> (u32, u32, u32, u32) {
    let (w, h) = (img.width(), img.height());
    let rgba = img.to_rgba8();

    let mut top = h;
    let mut bottom = 0;
    let mut left = w;
    let mut right = 0;

    for y in 0..h {
        for x in 0..w {
            let pixel = rgba.get_pixel(x, y);
            if pixel[3] > 0 {
                top = top.min(y);
                bottom = bottom.max(y);
                left = left.min(x);
                right = right.max(x);
            }
        }
    }

    if top > bottom || left > right {
        // 没有非透明像素
        return (0, 0, w, h);
    }

    (left, top, right - left + 1, bottom - top + 1)
}

/// 裁剪图像到有效像素区域
pub fn crop_to_content(img: &DynamicImage) -> DynamicImage {
    let (x, y, w, h) = auto_crop(img);
    img.crop_imm(x, y, w, h)
}

/// 按锚点将图像对齐到目标画布
///
/// 创建透明画布，根据锚点将图像放置到正确位置
pub fn align_to_canvas(
    img: &DynamicImage,
    canvas_width: u32,
    canvas_height: u32,
    anchor: Anchor,
) -> DynamicImage {
    let mut canvas = ImageBuffer::from_pixel(canvas_width, canvas_height, Rgba([0, 0, 0, 0]));

    let (img_w, img_h) = (img.width(), img.height());
    let (x, y) = calculate_anchor_position(img_w, img_h, canvas_width, canvas_height, anchor);

    // 将图像绘制到画布上
    let img_rgba = img.to_rgba8();
    for py in 0..img_h {
        for px in 0..img_w {
            let cx = x as i32 + px as i32;
            let cy = y as i32 + py as i32;
            if cx >= 0 && cx < canvas_width as i32 && cy >= 0 && cy < canvas_height as i32 {
                let pixel = img_rgba.get_pixel(px, py);
                if pixel[3] > 0 {
                    canvas.put_pixel(cx as u32, cy as u32, *pixel);
                }
            }
        }
    }

    DynamicImage::ImageRgba8(canvas)
}

fn calculate_anchor_position(
    img_w: u32,
    img_h: u32,
    canvas_w: u32,
    canvas_h: u32,
    anchor: Anchor,
) -> (i32, i32) {
    match anchor {
        Anchor::TopLeft => (0, 0),
        Anchor::TopCenter => ((canvas_w as i32 - img_w as i32) / 2, 0),
        Anchor::Center => (
            (canvas_w as i32 - img_w as i32) / 2,
            (canvas_h as i32 - img_h as i32) / 2,
        ),
        Anchor::CenterBottom => ((canvas_w as i32 - img_w as i32) / 2, canvas_h as i32 - img_h as i32),
    }
}

/// 缩放图像到指定尺寸（保持像素锐利，使用最近邻插值）
pub fn scale_nearest(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    img.resize_exact(width, height, image::imageops::FilterType::Nearest)
}

/// 完整的素材处理流程：去背 → 裁剪 → 缩放 → 对齐
pub fn process_asset_frame(
    img: &DynamicImage,
    target_width: u32,
    target_height: u32,
    anchor: Anchor,
    bg_threshold: u32,
    do_remove_bg: bool,
    do_crop: bool,
) -> DynamicImage {
    let mut result = img.clone();

    // 1. 去背景
    if do_remove_bg {
        result = remove_background(&result, bg_threshold);
    }

    // 2. 裁剪到有效区域
    if do_crop {
        result = crop_to_content(&result);
    }

    // 3. 如果图像大于目标尺寸，缩放
    if result.width() > target_width || result.height() > target_height {
        // 保持宽高比缩放
        let scale_x = target_width as f32 / result.width() as f32;
        let scale_y = target_height as f32 / result.height() as f32;
        let scale = scale_x.min(scale_y);
        let new_w = ((result.width() as f32 * scale) as u32).max(1);
        let new_h = ((result.height() as f32 * scale) as u32).max(1);
        result = scale_nearest(&result, new_w, new_h);
    }

    // 4. 对齐到画布
    result = align_to_canvas(&result, target_width, target_height, anchor);

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgba};

    fn create_test_image(w: u32, h: u32, color: Rgba<u8>) -> DynamicImage {
        let img = ImageBuffer::from_pixel(w, h, color);
        DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn test_color_distance_same() {
        let a = Rgba([255, 0, 0, 255]);
        let b = Rgba([255, 0, 0, 255]);
        assert_eq!(color_distance(&a, &b), 0);
    }

    #[test]
    fn test_color_distance_different() {
        let a = Rgba([0, 0, 0, 255]);
        let b = Rgba([255, 255, 255, 255]);
        assert!(color_distance(&a, &b) > 0);
    }

    #[test]
    fn test_auto_crop_all_transparent() {
        let img = create_test_image(10, 10, Rgba([0, 0, 0, 0]));
        let (x, y, w, h) = auto_crop(&img);
        assert_eq!((x, y, w, h), (0, 0, 10, 10));
    }

    #[test]
    fn test_auto_crop_with_content() {
        let mut img = ImageBuffer::from_pixel(10, 10, Rgba([0, 0, 0, 0]));
        img.put_pixel(3, 3, Rgba([255, 0, 0, 255]));
        img.put_pixel(7, 7, Rgba([0, 255, 0, 255]));
        let dyn_img = DynamicImage::ImageRgba8(img);
        let (x, y, w, h) = auto_crop(&dyn_img);
        assert_eq!((x, y), (3, 3));
        assert_eq!((w, h), (5, 5));
    }

    #[test]
    fn test_align_center_bottom() {
        let img = create_test_image(20, 30, Rgba([255, 0, 0, 255]));
        let aligned = align_to_canvas(&img, 100, 100, Anchor::CenterBottom);
        assert_eq!(aligned.width(), 100);
        assert_eq!(aligned.height(), 100);
    }
}
