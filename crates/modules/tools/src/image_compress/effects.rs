use super::codec::{MAX_PIXELS, color, enabled, number, problem};
use flyenv_shared::Result;
use image::{DynamicImage, Rgba, RgbaImage, imageops};
use serde_json::Value;
use std::sync::OnceLock;

pub(super) fn rotate(image: DynamicImage, angle: f64) -> Result<DynamicImage> {
    let (sin, cos) = angle.to_radians().sin_cos();
    let source = image.into_rgba8();
    let (width, height) = (f64::from(source.width()), f64::from(source.height()));
    let out_width = (width * cos.abs() + height * sin.abs()).ceil() as u32;
    let out_height = (height * cos.abs() + width * sin.abs()).ceil() as u32;
    if u64::from(out_width) * u64::from(out_height) > MAX_PIXELS {
        return Err(problem("Rotated image exceeds the pixel limit"));
    }
    let result = RgbaImage::from_fn(out_width, out_height, |x, y| {
        let dx = f64::from(x) + 0.5 - f64::from(out_width) / 2.;
        let dy = f64::from(y) + 0.5 - f64::from(out_height) / 2.;
        let sx = dx * cos + dy * sin + width / 2.;
        let sy = -dx * sin + dy * cos + height / 2.;
        if sx >= 0. && sy >= 0. && sx < width && sy < height {
            *source.get_pixel(sx as u32, sy as u32)
        } else {
            Rgba([0; 4])
        }
    });
    Ok(DynamicImage::ImageRgba8(result))
}

pub(super) fn normalize(image: DynamicImage) -> DynamicImage {
    let mut pixels = image.into_rgba8();
    let (mut low, mut high) = (255, 0);
    for pixel in pixels.pixels() {
        for channel in &pixel.0[..3] {
            low = low.min(*channel);
            high = high.max(*channel);
        }
    }
    if low < high {
        for pixel in pixels.pixels_mut() {
            for channel in &mut pixel.0[..3] {
                *channel = ((u16::from(*channel - low) * 255) / u16::from(high - low)) as u8;
            }
        }
    }
    DynamicImage::ImageRgba8(pixels)
}

pub(super) fn trim(image: DynamicImage) -> DynamicImage {
    let pixels = image.to_rgba8();
    let background = pixels.get_pixel(0, 0);
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (pixels.width(), pixels.height(), 0, 0);
    for (x, y, pixel) in pixels.enumerate_pixels() {
        if pixel
            .0
            .iter()
            .zip(background.0)
            .any(|(value, bg)| value.abs_diff(bg) > 10)
        {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x <= max_x && min_y <= max_y {
        image.crop_imm(min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
    } else {
        image
    }
}

fn load_overlay(path: &Value) -> Result<RgbaImage> {
    let path = path
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| problem("Select an overlay image"))?;
    if path.to_ascii_lowercase().ends_with(".svg") {
        use resvg::{tiny_skia, usvg};
        let bytes = super::read_image(std::path::Path::new(path))?;
        if bytes.len() > 2 * 1024 * 1024 {
            return Err(problem("SVG watermark exceeds 2 MiB"));
        }
        let mut options = usvg::Options::default();
        options.image_href_resolver.resolve_data = Box::new(|_, _, _| None);
        options.image_href_resolver.resolve_string = Box::new(|_, _| None);
        let tree = usvg::Tree::from_data(&bytes, &options).map_err(problem)?;
        let size = tree.size().to_int_size();
        let (w, h) = (size.width(), size.height());
        if u64::from(w) * u64::from(h) > MAX_PIXELS || w.max(h) > 16384 {
            return Err(problem("SVG watermark exceeds the pixel limit"));
        }
        let mut canvas = tiny_skia::Pixmap::new(w, h).ok_or_else(|| problem("Invalid SVG size"))?;
        resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut canvas.as_mut(),
        );
        return Ok(RgbaImage::from_fn(w, h, |x, y| {
            let c = canvas.pixels()[(y * w + x) as usize].demultiply();
            Rgba([c.red(), c.green(), c.blue(), c.alpha()])
        }));
    }
    let (_, image, _) = super::load(std::path::Path::new(path))?;
    Ok(image.into_rgba8())
}

fn blend(target: &mut Rgba<u8>, source: Rgba<u8>, opacity: f64, mode: &str) {
    let alpha = f64::from(source[3]) / 255. * opacity;
    let background = f64::from(target[3]) / 255.;
    let out_alpha = alpha + background * (1. - alpha);
    if out_alpha == 0. {
        return;
    }
    for channel in 0..3 {
        let a = f64::from(target[channel]) / 255.;
        let b = f64::from(source[channel]) / 255.;
        let mixed = match mode {
            "multiply" => a * b,
            "screen" => a + b - a * b,
            "overlay" if a < 0.5 => 2. * a * b,
            "overlay" => 1. - 2. * (1. - a) * (1. - b),
            "hard-light" if b < 0.5 => 2. * a * b,
            "hard-light" => 1. - 2. * (1. - a) * (1. - b),
            "soft-light" => (1. - 2. * b) * a * a + 2. * b * a,
            _ => b,
        };
        target[channel] = (255.
            * (alpha * ((1. - background) * b + background * mixed)
                + (1. - alpha) * background * a)
            / out_alpha)
            .round() as u8;
    }
    target[3] = (out_alpha * 255.).round() as u8;
}

fn texture(pixels: &mut RgbaImage, config: &Value) -> Result<()> {
    let kind = config["type"].as_str().unwrap_or("grid");
    let tint = color(config["color"].as_str(), [128, 128, 128, 102]);
    let size = number(config, "size", 20.).clamp(1., 1000.);
    let scale = number(config, "scale", 1.).clamp(0.05, 100.);
    let line = number(config, "lineWidth", 1.);
    let dot = number(config, "dotSize", 3.);
    let intensity = (number(config, "intensity", 0.05).clamp(0., 1.) * 255.) as u8;
    let opacity = number(config, "opacity", 0.3).clamp(0., 1.);
    let mode = config["blendMode"].as_str().unwrap_or("over");
    let (sin, cos) = number(config, "angle", 0.).to_radians().sin_cos();
    if kind == "custom" {
        let tile = load_overlay(&config["customImage"])?;
        let (w, h) = pixels.dimensions();
        let factor = (f64::from(w) / f64::from(tile.width()))
            .min(f64::from(h) / f64::from(tile.height()))
            * scale.min(1.);
        let (tw, th) = (
            f64::from(tile.width()) * factor,
            f64::from(tile.height()) * factor,
        );
        // Inverse-map a centered, rotated contain rectangle without allocating a scaled canvas.
        let fit = (f64::from(w) / (tw * cos.abs() + th * sin.abs()))
            .min(f64::from(h) / (tw * sin.abs() + th * cos.abs()))
            .min(1.);
        for (x, y, target) in pixels.enumerate_pixels_mut() {
            let dx = (f64::from(x) + 0.5 - f64::from(w) / 2.) / (factor * fit);
            let dy = (f64::from(y) + 0.5 - f64::from(h) / 2.) / (factor * fit);
            let sx = dx * cos + dy * sin + (f64::from(tile.width()) - 1.) / 2.;
            let sy = -dx * sin + dy * cos + (f64::from(tile.height()) - 1.) / 2.;
            if sx >= -0.5
                && sy >= -0.5
                && sx < f64::from(tile.width()) - 0.5
                && sy < f64::from(tile.height()) - 0.5
            {
                let source = tile.get_pixel(sx.round() as u32, sy.round() as u32);
                blend(target, *source, opacity, mode);
            }
        }
        return Ok(());
    }
    for (x, y, target) in pixels.enumerate_pixels_mut() {
        let dx = (f64::from(x) * cos + f64::from(y) * sin) / scale;
        let dy = (-f64::from(x) * sin + f64::from(y) * cos) / scale;
        let (rx, ry) = (dx.rem_euclid(size), dy.rem_euclid(size));
        let source = match kind {
            "dot" if (rx - size / 2.).hypot(ry - size / 2.) <= dot => Some(tint),
            "line" if (rx - ry).abs() <= line * std::f64::consts::FRAC_1_SQRT_2 => Some(tint),
            "grid" if rx < line || ry < line => Some(tint),
            "noise" => {
                let noise = x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663);
                Some(Rgba([
                    tint[0],
                    tint[1],
                    tint[2],
                    ((noise & 255) * u32::from(intensity) / 255) as u8,
                ]))
            }
            _ => None,
        };
        if let Some(source) = source {
            blend(target, source, opacity, mode);
        }
    }
    Ok(())
}

fn watermark_text(content: &Value) -> Result<RgbaImage> {
    static FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();
    let font = FONT
        .get_or_init(|| {
            let bytes = std::fs::read("/System/Library/Fonts/Hiragino Sans GB.ttc")
                .or_else(|_| std::fs::read("/System/Library/Fonts/Supplemental/Arial.ttf"))
                .ok()?;
            fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
        })
        .as_ref()
        .ok_or_else(|| problem("The system watermark font is unavailable"))?;
    let size = number(content, "fontSize", 44.).clamp(1., 512.) as f32;
    let text = content["text"].as_str().unwrap_or("水印");
    if text.chars().count() > 256 {
        return Err(problem("Watermark text exceeds 256 characters"));
    }
    let glyphs: Vec<_> = text.chars().map(|ch| font.rasterize(ch, size)).collect();
    let width = glyphs
        .iter()
        .map(|(metrics, _)| metrics.advance_width.ceil() as u32)
        .sum::<u32>()
        .max(1);
    let height = (size * 1.4).ceil() as u32;
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(problem("Watermark exceeds the pixel limit"));
    }
    let tint = color(content["color"].as_str(), [128, 128, 128, 255]);
    let mut pixels = RgbaImage::from_pixel(
        width,
        height,
        color(content["backgroundColor"].as_str(), [0; 4]),
    );
    let mut left = 0i64;
    for (metrics, raster) in glyphs {
        let top = (size.ceil() as i64 - metrics.height as i64 - i64::from(metrics.ymin)).max(0);
        for (index, coverage) in raster.into_iter().enumerate() {
            let x = left + i64::from(metrics.xmin) + (index % metrics.width) as i64;
            let y = top + (index / metrics.width) as i64;
            if x >= 0 && x < i64::from(width) && y < i64::from(height) {
                blend(
                    pixels.get_pixel_mut(x as u32, y as u32),
                    tint,
                    f64::from(coverage) / 255.,
                    "over",
                );
            }
        }
        left += metrics.advance_width.ceil() as i64;
    }
    Ok(pixels)
}

fn watermark(pixels: &mut RgbaImage, config: &Value) -> Result<()> {
    let image_mark = config["type"] == "image";
    let content = &config["content"];
    let options = &config["imageOptions"];
    let mut stamp = if image_mark {
        load_overlay(&options["imagePath"])?
    } else {
        watermark_text(content)?
    };
    let (width, height) = (pixels.width(), pixels.height());
    if image_mark {
        let dimension = |key: &str, total: u32| -> Option<f64> {
            let value = &options[key];
            value
                .as_f64()
                .or_else(|| {
                    let text = value.as_str()?.trim();
                    if let Ok(pixels) = text.parse::<f64>() {
                        return Some(pixels);
                    }
                    let percent = text.strip_suffix('%')?.parse::<f64>().ok()?;
                    Some(f64::from(total) * percent / 100.)
                })
                .filter(|value| value.is_finite() && *value > 0.)
        };
        let w = dimension("width", width);
        let h = dimension("height", height);
        let ratio = f64::from(stamp.width()) / f64::from(stamp.height());
        if w.is_some() || h.is_some() {
            let adjusted_w = w
                .unwrap_or_else(|| h.unwrap_or(1.) * ratio)
                .clamp(1., f64::from(width));
            let adjusted_h = h
                .unwrap_or_else(|| w.unwrap_or(1.) / ratio)
                .clamp(1., f64::from(height));
            if u64::from(stamp.width()) * adjusted_h as u64 > MAX_PIXELS {
                return Err(problem("Watermark resize exceeds the pixel limit"));
            }
            stamp = imageops::resize(
                &stamp,
                adjusted_w as u32,
                adjusted_h as u32,
                imageops::FilterType::Lanczos3,
            );
        }
    }
    let opacity = number(if image_mark { options } else { content }, "opacity", 0.6).clamp(0., 1.);
    let position = &config["position"];
    let remaining = (
        i64::from(width) - i64::from(stamp.width()),
        i64::from(height) - i64::from(stamp.height()),
    );
    let offset_x = number(position, "offsetX", 20.).clamp(-100000., 100000.) as i64;
    let offset_y = number(position, "offsetY", 20.).clamp(-100000., 100000.) as i64;
    let left = match position["horizontal"].as_str() {
        Some("left") => offset_x,
        Some("right") => remaining.0 - offset_x,
        _ => remaining.0 / 2,
    }
    .max(0);
    let top = match position["vertical"].as_str() {
        Some("top") => offset_y,
        Some("bottom") => remaining.1 - offset_y,
        _ => remaining.1 / 2,
    }
    .max(0);
    let repeat = config["repeat"] == "tile";
    let spacing = number(config, "spacing", 100.).clamp(0., 10_000.) as i64;
    for (x, y, target) in pixels.enumerate_pixels_mut() {
        let mut sx = i64::from(x) - left;
        let mut sy = i64::from(y) - top;
        if repeat {
            sx = sx.rem_euclid(i64::from(stamp.width()) + spacing);
            sy = sy.rem_euclid(i64::from(stamp.height()) + spacing);
        }
        if sx >= 0 && sy >= 0 && sx < i64::from(stamp.width()) && sy < i64::from(stamp.height()) {
            blend(
                target,
                *stamp.get_pixel(sx as u32, sy as u32),
                opacity,
                "over",
            );
        }
    }
    Ok(())
}

pub(super) fn apply_overlays(image: DynamicImage, config: &Value) -> Result<DynamicImage> {
    let texture_config = &config["texture"];
    let watermark_config = &config["watermark"];
    if !enabled(texture_config, "enabled") && !enabled(watermark_config, "enabled") {
        return Ok(image);
    }
    let mut pixels = image.into_rgba8();
    if enabled(texture_config, "enabled") {
        texture(&mut pixels, texture_config)?;
    }
    if enabled(watermark_config, "enabled") {
        watermark(&mut pixels, watermark_config)?;
    }
    Ok(DynamicImage::ImageRgba8(pixels))
}
