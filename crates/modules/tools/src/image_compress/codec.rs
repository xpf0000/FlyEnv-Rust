use flyenv_shared::{Error, Result};
use image::{DynamicImage, ImageEncoder, ImageFormat, ImageReader, Rgba, imageops};
use serde_json::Value;
use std::io::Cursor;

pub(super) const MAX_PIXELS: u64 = 16_777_216;
const MAX_DIMENSION: u32 = 16_384;

pub(super) fn problem(error: impl std::fmt::Display) -> Error {
    Error::new("imageCompress", error)
}

pub(super) fn reader(bytes: &[u8]) -> Result<ImageReader<Cursor<&[u8]>>> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader)
}

pub(super) fn number(value: &Value, key: &str, default: f64) -> f64 {
    value[key].as_f64().unwrap_or(default)
}

pub(super) fn enabled(value: &Value, key: &str) -> bool {
    value[key].as_bool() == Some(true)
}

fn apply_edges(image: DynamicImage, config: &Value, jpeg: bool) -> DynamicImage {
    let opacity = number(config, "opacity", 1.).clamp(0., 1.);
    let (width, height) = (image.width(), image.height());
    let border = &config["border"];
    let edge = if enabled(border, "enabled") {
        (number(border, "width", 1.).max(1.) as u32).min(width.min(height).div_ceil(2))
    } else {
        0
    };
    let corners = &config["roundedCorners"];
    let radius = if enabled(corners, "enabled") {
        number(corners, "radius", 8.).clamp(0., f64::from(width.min(height)) / 2.)
    } else {
        0.
    };
    if edge == 0 && radius == 0. && opacity == 1. {
        return image;
    }
    let color = color(border["color"].as_str(), [189, 189, 189, 255]);
    let mut pixels = image.into_rgba8();
    for (x, y, pixel) in pixels.enumerate_pixels_mut() {
        pixel[3] = (f64::from(pixel[3]) * opacity).round() as u8;
        let dx = f64::from(x.min(width - 1 - x)) + 0.5;
        let dy = f64::from(y.min(height - 1 - y)) + 0.5;
        if dx.min(dy) < f64::from(edge) {
            *pixel = color;
        }
        if radius > 0. {
            let distance = (radius - dx).max(0.).hypot((radius - dy).max(0.));
            pixel[3] = (f64::from(pixel[3]) * (radius + 0.5 - distance).clamp(0., 1.)) as u8;
            if jpeg {
                let alpha = f64::from(pixel[3]) / 255.;
                for channel in &mut pixel.0[..3] {
                    *channel = (f64::from(*channel) * alpha + 255. * (1. - alpha)).round() as u8;
                }
                pixel[3] = 255;
            }
        }
    }
    DynamicImage::ImageRgba8(pixels)
}

pub(super) fn color(value: Option<&str>, fallback: [u8; 4]) -> Rgba<u8> {
    Rgba(
        value
            .and_then(|value| value.parse::<csscolorparser::Color>().ok())
            .map_or(fallback, |value| value.to_rgba8()),
    )
}

fn resize_checked(
    image: &DynamicImage,
    width: u32,
    height: u32,
    filter: imageops::FilterType,
) -> Result<DynamicImage> {
    if width > MAX_DIMENSION
        || height > MAX_DIMENSION
        || u64::from(width) * u64::from(height) > MAX_PIXELS
        || u64::from(image.width()) * u64::from(height) > MAX_PIXELS
    {
        return Err(problem("The requested resize exceeds the pixel limit"));
    }
    Ok(image.resize_exact(width, height, filter))
}

fn resize(image: DynamicImage, config: &Value) -> Result<DynamicImage> {
    let (width, height) = (image.width(), image.height());
    let target = |key: &str| {
        config[key]
            .as_u64()
            .filter(|value| (1..=9999).contains(value))
            .map(|value| value as u32)
    };
    let (target_width, target_height) = (target("width"), target("height"));
    let filter = match config["kernel"].as_str() {
        Some("nearest") => imageops::FilterType::Nearest,
        Some("linear") => imageops::FilterType::Triangle,
        Some("lanczos2" | "lanczos3") => imageops::FilterType::Lanczos3,
        _ => imageops::FilterType::CatmullRom,
    };
    let limit = |factor: f64| {
        let factor = if config["withoutEnlargement"].as_bool() != Some(false) {
            factor.min(1.)
        } else {
            factor
        };
        if enabled(config, "withoutReduction") {
            factor.max(1.)
        } else {
            factor
        }
    };
    let scale = |length: u32, ratio: f64| (f64::from(length) * ratio).round().max(1.) as u32;
    match (target_width, target_height) {
        (None, None) => Ok(image),
        (Some(w), None) => {
            let ratio = limit(f64::from(w) / f64::from(width));
            resize_checked(&image, scale(width, ratio), scale(height, ratio), filter)
        }
        (None, Some(h)) => {
            let ratio = limit(f64::from(h) / f64::from(height));
            resize_checked(&image, scale(width, ratio), scale(height, ratio), filter)
        }
        (Some(w), Some(h)) => {
            let rw = f64::from(w) / f64::from(width);
            let rh = f64::from(h) / f64::from(height);
            let cover = !matches!(
                config["fit"].as_str(),
                Some("contain" | "inside" | "outside" | "fill")
            );
            let ratio = limit(if cover || config["fit"] == "outside" {
                rw.max(rh)
            } else {
                rw.min(rh)
            });
            let (new_width, new_height) = if config["fit"] == "fill" {
                (scale(width, limit(rw)), scale(height, limit(rh)))
            } else {
                (scale(width, ratio), scale(height, ratio))
            };
            // Avoid allocating the uncropped intermediate of very tall or wide cover requests.
            if cover && new_width >= w && new_height >= h {
                let crop_width = scale(w, 1. / ratio).min(width);
                let crop_height = scale(h, 1. / ratio).min(height);
                let cropped = image.crop_imm(
                    (width - crop_width) / 2,
                    (height - crop_height) / 2,
                    crop_width,
                    crop_height,
                );
                return resize_checked(&cropped, w, h, filter);
            }
            resize_checked(&image, new_width, new_height, filter)
        }
    }
}

pub(super) fn transform(
    mut image: DynamicImage,
    config: &Value,
    jpeg: bool,
) -> Result<DynamicImage> {
    if u64::from(image.width()) * u64::from(image.height()) > MAX_PIXELS {
        return Err(problem("Image exceeds the processing pixel limit"));
    }
    image = resize(image, config)?;
    if enabled(config, "flip") {
        image = image.flipv();
    }
    if enabled(config, "flop") {
        image = image.fliph();
    }
    image = match number(config, "rotate", 0.).rem_euclid(360.) {
        90. => image.rotate90(),
        180. => image.rotate180(),
        270. => image.rotate270(),
        0. => image,
        angle => super::effects::rotate(image, angle)?,
    };
    let blur = number(config, "blur", 0.).clamp(0., 20.);
    if blur > 0. {
        image = image.blur(blur as f32);
    }
    let sigma = number(&config["sharpen"], "sigma", 0.).clamp(0., 20.);
    if sigma > 0. {
        image = image.unsharpen(sigma as f32, 0);
    }
    let modulation = &config["modulate"];
    let hue = number(modulation, "hue", 0.) as i32;
    if hue != 0 {
        image = image.huerotate(hue);
    }
    let brightness = number(modulation, "brightness", 1.).clamp(0., 4.);
    let saturation = number(modulation, "saturation", 1.).clamp(0., 4.);
    let gamma = number(config, "gamma", 1.).clamp(0.1, 4.);
    let threshold = config["threshold"]["enabled"].as_bool().unwrap_or(false);
    let level = number(&config["threshold"], "value", 128.);
    let grayscale = enabled(config, "grayscale") || config["toColorspace"] == "b-w";
    let negate = enabled(config, "negate");
    if grayscale || negate || threshold || brightness != 1. || saturation != 1. || gamma != 1. {
        let mut pixels = image.into_rgba8();
        let channel = |value: f64| value.clamp(0., 255.).round() as u8;
        for pixel in pixels.pixels_mut() {
            let light = f64::from(pixel[0]) * 0.2126
                + f64::from(pixel[1]) * 0.7152
                + f64::from(pixel[2]) * 0.0722;
            for value in &mut pixel.0[..3] {
                let saturated = if grayscale {
                    light
                } else {
                    light + (f64::from(*value) - light) * saturation
                };
                let corrected = 255. * (saturated.max(0.) / 255.).powf(1. / gamma) * brightness;
                let corrected = if negate { 255. - corrected } else { corrected };
                *value = channel(if threshold {
                    if light >= level { 255. } else { 0. }
                } else {
                    corrected
                });
            }
        }
        image = DynamicImage::ImageRgba8(pixels);
    }
    if enabled(config, "normalise") {
        image = super::effects::normalize(image);
    }
    if enabled(config, "trim") {
        image = super::effects::trim(image);
    }
    image = super::effects::apply_overlays(image, config)?;
    Ok(apply_edges(image, config, jpeg))
}

pub(super) fn encode(image: &DynamicImage, format: &str, config: &Value) -> Result<Vec<u8>> {
    let compressed = config["compressOpen"].as_bool() != Some(false);
    let quality = |key: &str, default: f64| {
        (if compressed {
            number(&config[key], "quality", default)
        } else {
            default
        })
        .clamp(1., 100.)
    };
    let mut bytes = Vec::new();
    match format {
        "jpeg" | "jpg" => {
            let pixels = image.to_rgb8();
            let options = &config["jpeg"];
            bytes = std::panic::catch_unwind(|| -> Result<Vec<u8>> {
                let mut encoder = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);
                if !compressed || !enabled(options, "mozjpeg") {
                    encoder.set_fastest_defaults();
                }
                encoder.set_optimize_scans(false);
                if compressed && enabled(options, "progressive") {
                    encoder.set_progressive_mode();
                }
                encoder.set_optimize_coding(compressed);
                encoder.set_quality(quality("jpeg", 80.) as f32);
                encoder.set_size(pixels.width() as usize, pixels.height() as usize);
                let sampling = match options["chromaSubsampling"].as_str() {
                    Some("4:4:4") if compressed => (1, 1),
                    Some("4:2:2") if compressed => (2, 1),
                    _ => (2, 2),
                };
                encoder.set_chroma_sampling_pixel_sizes(sampling, sampling);
                let mut output = encoder.start_compress(Vec::new())?;
                output.write_scanlines(pixels.as_raw())?;
                Ok(output.finish()?)
            })
            .map_err(|_| problem("JPEG encoder failed"))??;
        }
        "png" => {
            let rgba = image.to_rgba8();
            let options = &config["png"];
            let mut encoder = png::Encoder::new(&mut bytes, rgba.width(), rgba.height());
            let level = if compressed {
                number(options, "compressionLevel", 6.).clamp(0., 9.) as u8
            } else {
                6
            };
            encoder.set_deflate_compression(if level == 0 {
                png::DeflateCompression::NoCompression
            } else {
                png::DeflateCompression::Level(level)
            });
            if compressed && options["adaptiveFiltering"].as_bool() == Some(false) {
                encoder.set_filter(png::Filter::NoFilter);
            }
            if compressed && enabled(options, "palette") {
                let colors = (quality("png", 80.) * 254. / 100.).round() as usize + 2;
                let quantizer = color_quant::NeuQuant::new(10, colors, rgba.as_raw());
                let palette = quantizer.color_map_rgba();
                let indices: Vec<u8> = rgba
                    .pixels()
                    .map(|p| quantizer.index_of(&p.0) as u8)
                    .collect();
                encoder.set_color(png::ColorType::Indexed);
                encoder.set_palette(
                    palette
                        .chunks_exact(4)
                        .flat_map(|p| p[..3].iter().copied())
                        .collect::<Vec<_>>(),
                );
                encoder.set_trns(palette.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>());
                encoder
                    .write_header()
                    .map_err(problem)?
                    .write_image_data(&indices)
                    .map_err(problem)?;
            } else {
                encoder.set_color(png::ColorType::Rgba);
                encoder
                    .write_header()
                    .map_err(problem)?
                    .write_image_data(rgba.as_raw())
                    .map_err(problem)?;
            }
        }
        "webp" => {
            let pixels = image.to_rgba8();
            let encoder =
                webp::Encoder::from_rgba(pixels.as_raw(), pixels.width(), pixels.height());
            let mut options = webp::WebPConfig::new()
                .map_err(|_| problem("Could not initialize WebP encoder"))?;
            options.lossless = i32::from(compressed && enabled(&config["webp"], "lossless"));
            options.quality = quality("webp", 80.) as f32;
            if compressed {
                options.alpha_quality =
                    number(&config["webp"], "alphaQuality", 100.).clamp(0., 100.) as i32;
                options.method = number(&config["webp"], "effort", 4.).clamp(0., 6.) as i32;
                options.use_sharp_yuv = i32::from(enabled(&config["webp"], "smartSubsample"));
                options.near_lossless = if enabled(&config["webp"], "nearLossless") {
                    60
                } else {
                    100
                };
            }
            bytes.extend_from_slice(
                &encoder
                    .encode_advanced(&options)
                    .map_err(|e| problem(format!("{e:?}")))?,
            );
        }
        "avif" => {
            let rgba = image.to_rgba8();
            let speed = 10 - number(&config["avif"], "effort", 4.).clamp(1., 9.) as u8;
            image::codecs::avif::AvifEncoder::new_with_speed_quality(
                &mut bytes,
                speed,
                quality("avif", 50.) as u8,
            )
            .write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(problem)?;
        }
        "heif" => return super::system_codec::encode_heif(image, quality("heif", 50.) as u32),
        "gif" | "tiff" => image
            .write_to(
                &mut Cursor::new(&mut bytes),
                if format == "gif" {
                    ImageFormat::Gif
                } else {
                    ImageFormat::Tiff
                },
            )
            .map_err(problem)?,
        _ => return Err(problem(format!("Unsupported output format: {format}"))),
    }
    Ok(bytes)
}
