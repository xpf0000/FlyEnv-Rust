use super::*;
use image::{Rgba, RgbaImage};
use serde_json::json;

fn fixture(path: &Path) -> Vec<u8> {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_fn(48, 32, |x, y| {
        Rgba([x as u8 * 4, y as u8 * 7, 120, 255])
    }));
    let bytes = encode(&image, "png", &Value::Null).unwrap();
    fs::write(path, &bytes).unwrap();
    bytes
}

#[test]
fn overwrite_requires_a_backup_and_preserves_its_original_bytes() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("sample.png");
    let before = fixture(&source);
    let backup = root.path().join("backups");
    fs::create_dir(&backup).unwrap();
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    let result = images
        .batch(BatchInput {
            paths: vec![source.clone()],
            directory: backup.clone(),
            overwrite: true,
            config: json!({"width":24,"format":"none"}).to_string(),
        })
        .unwrap();
    assert!(result.items[0].error.is_none());
    assert_eq!(fs::read(backup.join("sample.png")).unwrap(), before);
    assert_eq!(load(&source).unwrap().2.width, 24);
    assert_eq!(result.trial, "started");
    assert_eq!(
        Images::new(&private.path().canonicalize().unwrap())
            .settings()
            .unwrap()
            .trial,
        "running"
    );
}

#[test]
fn destination_collision_does_not_stop_an_independent_item() {
    let root = tempfile::tempdir().unwrap();
    let png = root.path().join("same.png");
    let jpg = root.path().join("same.jpg");
    let good = root.path().join("good.png");
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    fixture(&png);
    fixture(&jpg);
    fixture(&good);
    let private = tempfile::tempdir().unwrap();
    let result = Images::new(&private.path().canonicalize().unwrap())
        .batch(BatchInput {
            paths: vec![png, jpg, good],
            directory: output.clone(),
            overwrite: false,
            config: json!({"format":"webp"}).to_string(),
        })
        .unwrap();
    assert!(result.items[0].error.is_some());
    assert!(result.items[1].error.is_some());
    assert!(result.items[2].error.is_none());
    assert!(output.join("good.webp").is_file());
    assert!(!output.join("same.webp").exists());
}

#[test]
fn expired_trial_cannot_write_any_output() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("sample.png");
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    fixture(&source);
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    images
        .write_preferences(&Preferences {
            config: Value::Null,
            trial_start: now().unwrap() - TRIAL_SECONDS - 1,
        })
        .unwrap();
    let result = images.batch(BatchInput {
        paths: vec![source],
        directory: output.clone(),
        overwrite: false,
        config: "{}".into(),
    });
    assert_eq!(result.err().unwrap().code, "imageTrialExpired");
    assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    assert_eq!(images.trial(1, 1 + TRIAL_SECONDS).unwrap(), "running");
}

#[test]
fn rounded_edges_and_border_keep_their_rgba_values_after_encoding() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_pixel(32, 20, Rgba([95, 45, 160, 255])));
    let config = json!({"grayscale":true,"opacity":0.5,"border":{"enabled":true,"width":2,"color":"#FF0000"},
        "roundedCorners":{"enabled":true,"radius":7}});
    let image = transform(source, &config, false).unwrap();
    let bytes = encode(&image, "png", &config).unwrap();
    let pixels = reader(&bytes).unwrap().decode().unwrap().into_rgba8();
    assert_eq!(pixels.get_pixel(0, 0)[3], 0);
    assert_eq!(pixels.get_pixel(0, 10).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(16, 10)[3], 128);
}

#[test]
#[cfg(target_os = "macos")]
fn preview_reports_decoded_dimensions_for_every_output_format() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("sample.png");
    fixture(&input);
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    for format in ["jpeg", "png", "webp", "avif", "gif", "tiff", "heif"] {
        let preview = images
            .preview(PreviewInput {
                path: input.clone(),
                kind: "basic".into(),
                format: format.into(),
                config:
                    json!({"width":24,"format":format,"jpeg":{"mozjpeg":true,"progressive":true}})
                        .to_string(),
            })
            .unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert_eq!(
            (preview.result.width, preview.result.height),
            (24, 16),
            "{format}"
        );
        let output = root.path().join(format!("output.{format}"));
        assert!(
            images
                .export(Export {
                    path: output.clone(),
                    preview_id: preview.preview_id
                })
                .unwrap(),
            "{format}"
        );
        assert_eq!(load(&output).unwrap().2.width, 24, "{format}");
    }
}

#[test]
fn resize_rejects_large_allocations_before_transforming() {
    let wide = DynamicImage::new_rgba8(10000, 1);
    assert!(
        transform(
            wide,
            &json!({"height": 9999, "withoutEnlargement": false}),
            false
        )
        .is_err()
    );
    let small = DynamicImage::new_rgba8(32, 24);
    assert!(
        transform(
            small,
            &json!({"width": 9999, "height": 9999, "withoutEnlargement": false}),
            false
        )
        .is_err()
    );
}

#[test]
fn png_palette_and_quality_reach_the_encoder() {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_fn(96, 64, |x, y| {
        Rgba([x as u8, y as u8, ((x * y) % 256) as u8, 255])
    }));
    let indexed = |quality| {
        let bytes = encode(
            &image,
            "png",
            &json!({"png": {"palette": true, "quality": quality}}),
        )
        .unwrap();
        let png = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        assert_eq!(png.info().color_type, png::ColorType::Indexed);
        png.info().palette.as_ref().unwrap().len() / 3
    };
    assert!(indexed(25) < indexed(90));
}
