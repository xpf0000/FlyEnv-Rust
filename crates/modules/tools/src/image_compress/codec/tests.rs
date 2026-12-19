use super::*;
use image::{ImageDecoder, RgbaImage};
use serde_json::json;

fn sample() -> DynamicImage {
    DynamicImage::ImageRgba8(RgbaImage::from_fn(48, 32, |x, y| {
        Rgba([(x * 63) as u8, (x * y) as u8, (y * 39) as u8, 255])
    }))
}

#[test]
fn metadata_survives_conversion_only_when_requested() {
    let exif = b"II*\0\x08\0\0\0\0\0\0\0\0\0";
    let icc = lcms2::Profile::new_srgb().icc().unwrap();
    let mut source = Vec::new();
    let mut info = png::Info::with_size(48, 32);
    info.color_type = png::ColorType::Rgba;
    info.exif_metadata = Some(exif.to_vec().into());
    info.icc_profile = Some(icc.clone().into());
    png::Encoder::with_info(&mut source, info)
        .unwrap()
        .write_header()
        .unwrap()
        .write_image_data(sample().as_bytes())
        .unwrap();
    for format in ["jpeg", "png", "webp"] {
        for keep in [true, false] {
            let bytes =
                encode_source(&sample(), format, &json!({"withMetadata":keep}), &source).unwrap();
            let mut decoder = reader(&bytes).unwrap().into_decoder().unwrap();
            assert_eq!(
                decoder.exif_metadata().unwrap().as_deref(),
                keep.then_some(exif.as_slice()),
                "{format}"
            );
            assert_eq!(
                decoder.icc_profile().unwrap().as_deref(),
                keep.then_some(icc.as_slice()),
                "{format}"
            );
            reader(&bytes).unwrap().decode().unwrap();
        }
    }
}

#[test]
fn kernels_and_fast_shrink_are_distinct() {
    let scale = |kernel: &str, fast: bool| {
        resize(
            sample(),
            &json!({"width":8,"kernel":kernel,"fastShrinkOnLoad":fast}),
        )
        .unwrap()
    };
    assert_ne!(scale("lanczos2", false), scale("lanczos3", false));
    assert_ne!(scale("lanczos3", true), scale("lanczos3", false));
}

#[test]
#[cfg(target_os = "macos")]
fn color_space_proofs_preserve_alpha() {
    for space in ["rgb", "cmyk", "lab"] {
        let output = metadata::map_space(sample(), &json!(space)).unwrap();
        assert_ne!(output, sample(), "{space}");
        assert!(output.to_rgba8().pixels().all(|pixel| pixel[3] == 255));
    }
}

#[test]
fn custom_svg_contains_and_rotates_without_tiling() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stripe.svg");
    std::fs::write(&path,r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="2"><rect width="8" height="2" fill="red"/></svg>"#).unwrap();
    let result=transform(DynamicImage::new_rgba8(32,32),&json!({"texture":{"type":"custom","enabled":true,"customImage":path,"opacity":1,"angle":90}}),false).unwrap().into_rgba8();
    assert_eq!(result.get_pixel(16, 4).0, [255, 0, 0, 255]);
    assert_eq!(result.get_pixel(4, 16).0, [0; 4]);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires libavif avifenc and avifdec"]
fn avif_lossless_pixel_roundtrip() {
    let encoded = encode(&sample(), "avif", &json!({"avif":{"lossless":true}})).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.avif");
    let png = dir.path().join("decoded.png");
    std::fs::write(&path, encoded).unwrap();
    assert!(
        std::process::Command::new("avifdec")
            .arg(path)
            .arg(&png)
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(
        image::open(png).unwrap().into_rgba8(),
        sample().into_rgba8()
    );
}

#[cfg(target_os = "macos")]
#[test]
fn cjk_and_latin_text_and_white_jpeg_corners() {
    for text in ["水印", "FlyEnv"] {
        let config = json!({
            "watermark":{"enabled":true,"type":"text","content":{"text":text,"fontSize":24,"color":"red"},
                "position":{"horizontal":"center","vertical":"center","offsetX":0,"offsetY":0}},
            "roundedCorners":{"enabled":true,"radius":12}
        });
        let result = transform(DynamicImage::new_rgba8(180, 64), &config, true)
            .unwrap()
            .into_rgba8();
        assert!(result.pixels().any(|p| p[0] > p[1]), "{text}");
        assert_eq!(result.get_pixel(0, 0).0, [255; 4]);
    }
}
