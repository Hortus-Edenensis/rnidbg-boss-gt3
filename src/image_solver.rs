use anyhow::{anyhow, Context, Result};
use image::{DynamicImage, GrayImage, ImageReader, Luma};
use imageproc::edges::canny;
use std::path::Path;

use crate::types::SliderSolveReport;

#[derive(Debug, Clone, Copy)]
pub struct EdgeConfig {
    pub low_threshold: f32,
    pub high_threshold: f32,
}

impl Default for EdgeConfig {
    fn default() -> Self {
        Self {
            low_threshold: 40.0,
            high_threshold: 110.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct CropBox {
    left: u32,
    top: u32,
    width: u32,
    height: u32,
}

pub fn solve_slider_offset_from_paths(
    background_path: &Path,
    slider_path: &Path,
    edges: EdgeConfig,
) -> Result<SliderSolveReport> {
    let background = ImageReader::open(background_path)
        .with_context(|| {
            format!(
                "failed to open background image: {}",
                background_path.display()
            )
        })?
        .decode()
        .with_context(|| {
            format!(
                "failed to decode background image: {}",
                background_path.display()
            )
        })?;
    let slider = ImageReader::open(slider_path)
        .with_context(|| format!("failed to open slider image: {}", slider_path.display()))?
        .decode()
        .with_context(|| format!("failed to decode slider image: {}", slider_path.display()))?;
    solve_slider_offset(background, slider, edges)
}

pub fn solve_slider_offset_from_bytes(
    background_bytes: &[u8],
    slider_bytes: &[u8],
    edges: EdgeConfig,
) -> Result<SliderSolveReport> {
    let background = image::load_from_memory(background_bytes)
        .context("failed to decode background image bytes")?;
    let slider =
        image::load_from_memory(slider_bytes).context("failed to decode slider image bytes")?;
    solve_slider_offset(background, slider, edges)
}

fn solve_slider_offset(
    background: DynamicImage,
    slider: DynamicImage,
    edges: EdgeConfig,
) -> Result<SliderSolveReport> {
    let background_luma = dynamic_to_solver_luma(&background);
    let slider_luma = dynamic_to_solver_luma(&slider);
    let background_edges = canny(&background_luma, edges.low_threshold, edges.high_threshold);
    let slider_edges = canny(&slider_luma, edges.low_threshold, edges.high_threshold);
    let crop = detect_slider_crop(&slider, &slider_edges)?;

    if crop.width == 0 || crop.height == 0 {
        return Err(anyhow!("slider crop is empty"));
    }
    if crop.width > background_edges.width() || crop.height > background_edges.height() {
        return Err(anyhow!("slider crop exceeds background dimensions"));
    }

    let mut edge_pixels = 0u32;
    let mut best_score = 0u32;
    let mut best_x = 0u32;
    let max_x = background_edges.width().saturating_sub(crop.width);

    for y in crop.top..crop.top + crop.height {
        for x in crop.left..crop.left + crop.width {
            if slider_edges.get_pixel(x, y).0[0] > 0 {
                edge_pixels += 1;
            }
        }
    }
    if edge_pixels == 0 {
        return Err(anyhow!("slider edge map has no active pixels"));
    }

    for candidate_x in 0..=max_x {
        let mut score = 0u32;
        for local_y in 0..crop.height {
            let slider_y = crop.top + local_y;
            for local_x in 0..crop.width {
                let slider_x = crop.left + local_x;
                if slider_edges.get_pixel(slider_x, slider_y).0[0] == 0 {
                    continue;
                }
                let bg_x = candidate_x + local_x;
                if background_edges.get_pixel(bg_x, slider_y).0[0] > 0 {
                    score += 1;
                }
            }
        }
        if score > best_score {
            best_score = score;
            best_x = candidate_x;
        }
    }

    Ok(SliderSolveReport {
        image_width: background_edges.width(),
        image_height: background_edges.height(),
        slider_width: slider.width(),
        slider_height: slider.height(),
        offset_x: best_x,
        best_score,
        max_score: edge_pixels,
        confidence: best_score as f32 / edge_pixels as f32,
        edge_pixels,
        crop_left: crop.left,
        crop_top: crop.top,
        crop_width: crop.width,
        crop_height: crop.height,
    })
}

fn dynamic_to_solver_luma(image: &DynamicImage) -> GrayImage {
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut out = GrayImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let pixel = rgba.get_pixel(x, y).0;
            let alpha = pixel[3] as f32 / 255.0;
            let blended_r = pixel[0] as f32 * alpha + 255.0 * (1.0 - alpha);
            let blended_g = pixel[1] as f32 * alpha + 255.0 * (1.0 - alpha);
            let blended_b = pixel[2] as f32 * alpha + 255.0 * (1.0 - alpha);
            let luma = (0.299 * blended_r + 0.587 * blended_g + 0.114 * blended_b).round() as u8;
            out.put_pixel(x, y, Luma([luma]));
        }
    }
    out
}

fn detect_slider_crop(slider: &DynamicImage, slider_edges: &GrayImage) -> Result<CropBox> {
    let rgba = slider.to_rgba8();
    let mut min_x = slider.width();
    let mut min_y = slider.height();
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..slider.height() {
        for x in 0..slider.width() {
            let alpha = rgba.get_pixel(x, y).0[3];
            let edge = slider_edges.get_pixel(x, y).0[0];
            if alpha <= 8 && edge == 0 {
                continue;
            }
            found = true;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }

    if !found {
        return Err(anyhow!("failed to locate non-empty slider crop"));
    }

    Ok(CropBox {
        left: min_x,
        top: min_y,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, GrayImage, ImageBuffer, Rgba};

    #[test]
    fn finds_offset_in_synthetic_images() {
        let mut bg: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(220, 100, Rgba([240, 240, 240, 255]));
        for y in 20..80 {
            bg.put_pixel(137, y, Rgba([20, 20, 20, 255]));
            bg.put_pixel(138, y, Rgba([20, 20, 20, 255]));
            bg.put_pixel(139, y, Rgba([20, 20, 20, 255]));
        }
        let mut slider: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(60, 100, Rgba([0, 0, 0, 0]));
        for y in 20..80 {
            slider.put_pixel(12, y, Rgba([20, 20, 20, 255]));
            slider.put_pixel(13, y, Rgba([20, 20, 20, 255]));
            slider.put_pixel(14, y, Rgba([20, 20, 20, 255]));
        }
        let report = solve_slider_offset(
            DynamicImage::ImageRgba8(bg),
            DynamicImage::ImageRgba8(slider),
            EdgeConfig::default(),
        )
        .expect("solve synthetic slider");
        assert!((136..=138).contains(&report.offset_x));
        assert!(report.confidence > 0.5);
    }

    #[test]
    fn crop_detection_ignores_transparent_padding() {
        let slider = DynamicImage::ImageRgba8(ImageBuffer::from_fn(32, 32, |x, y| {
            if (10..=12).contains(&x) && (8..=24).contains(&y) {
                Rgba([0, 0, 0, 255])
            } else {
                Rgba([0, 0, 0, 0])
            }
        }));
        let edges: GrayImage = canny(&slider.to_luma8(), 10.0, 50.0);
        let crop = detect_slider_crop(&slider, &edges).expect("crop");
        assert_eq!(crop.left, 10);
        assert_eq!(crop.top, 8);
        assert!(crop.width >= 3);
        assert!(crop.height >= 17);
    }
}
