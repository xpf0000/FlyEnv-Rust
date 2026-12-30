use super::*;
use image::{Rgba, RgbaImage};
use serde_json::json;

#[cfg(test)]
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
fn same_directory_batch_preserves_originals_and_prior_copies() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let a = base.join("first.photo.png");
    let b = base.join("second.png");
    let a_bytes = fixture(&a);
    let b_bytes = fixture(&b);
    let prior = base.join("first.photo-compressed.png");
    fs::write(&prior, b"unrelated").unwrap();
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    for (format, first, second) in [
        (
            "none",
            "first.photo-compressed-2.png",
            "second-compressed.png",
        ),
        (
            "png",
            "first.photo-compressed-3.png",
            "second-compressed-2.png",
        ),
        ("webp", "first.photo.webp", "second.webp"),
    ] {
        let result = images
            .batch(BatchInput {
                paths: vec![a.clone(), b.clone()],
                directory: base.clone(),
                overwrite: false,
                config: json!({"format":format,"width":24}).to_string(),
            })
            .unwrap();
        for (row, name) in result.items.iter().zip([first, second]) {
            assert_eq!(row.output, Some(base.join(name)), "{:?}", row.error);
            assert_eq!(image::image_dimensions(base.join(name)).unwrap(), (24, 16));
        }
        assert_eq!(fs::read(&a).unwrap(), a_bytes);
        assert_eq!(fs::read(&b).unwrap(), b_bytes);
        assert_eq!(fs::read(&prior).unwrap(), b"unrelated");
    }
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

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn pinned_source_and_destination_reject_changes_and_symlinks() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let input = base.join("input.png");
    let bytes = fixture(&input);
    let source = destination::Source::new(&input).unwrap();
    fs::rename(&input, base.join("old.png")).unwrap();
    fs::write(&input, &bytes).unwrap();
    assert!(source.publish(&input, &bytes, &input, b"new").is_err());
    let source = destination::Source::new(&input).unwrap();
    fs::write(&input, b"changed").unwrap();
    assert!(source.publish(&input, &bytes, &input, b"new").is_err());
    assert_eq!(fs::read(&input).unwrap(), b"changed");

    let out = base.join("out");
    fs::create_dir(&out).unwrap();
    let dir = destination::Directory::open(&out).unwrap();
    symlink(&base, out.join("redirect")).unwrap();
    assert!(
        dir.save(&out, &out.join("redirect/unexpected.png"), &bytes, false)
            .is_err()
    );
    assert!(!base.join("unexpected.png").exists());
    fs::rename(&out, base.join("gone")).unwrap();
    fs::create_dir(&out).unwrap();
    assert!(
        dir.save(&out, &out.join("test.png"), &bytes, false)
            .is_err()
    );
    assert_eq!(fs::read_dir(out).unwrap().count(), 0);
}

#[test]
fn errors_leave_sources_intact_and_retryable() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let input = base.join("input.png");
    let bytes = fixture(&input);
    let out = base.join("out");
    fs::create_dir(&out).unwrap();
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    let run = |directory: &Path, overwrite: bool| {
        images
            .batch(BatchInput {
                paths: vec![input.clone()],
                directory: directory.to_owned(),
                overwrite,
                config: "{\"width\": 24}".into(),
            })
            .unwrap()
            .items
            .remove(0)
    };
    let copy = run(&base, false);
    assert_eq!(copy.output, Some(base.join("input-compressed.png")));
    assert_eq!(fs::read(&input).unwrap(), bytes);
    assert!(run(&base, true).error.is_some());
    fs::write(out.join("input.png"), b"unrelated").unwrap();
    assert!(run(&out, true).error.is_some());
    assert_eq!(fs::read(&input).unwrap(), bytes);
    assert_eq!(fs::read(out.join("input.png")).unwrap(), b"unrelated");
    fs::remove_file(out.join("input.png")).unwrap();
    assert!(run(&out, true).error.is_none());
    assert_eq!(fs::read(out.join("input.png")).unwrap(), bytes);
}

#[test]
fn scan_lists_paths_first_and_batch_reports_progress_without_reordering() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let bad = base.join("bad.png");
    fs::write(&bad, b"bad").unwrap();
    let good = base.join("good.png");
    fixture(&good);
    let paths = vec![bad, good];
    let listed = list(Paths {
        paths: paths.clone(),
    })
    .unwrap();
    assert!(listed.iter().all(|i| i.info.is_none() && i.error.is_none()));
    let scanned = scan(Paths {
        paths: paths.clone(),
    })
    .unwrap();
    assert!(scanned[0].error.is_some());
    assert_eq!(scanned[1].info.as_ref().unwrap().width, 48);

    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    let out = base.join("out");
    fs::create_dir(&out).unwrap();
    let request = || BatchInput {
        paths: paths.clone(),
        directory: out.clone(),
        overwrite: false,
        config: "{\"width\":1024,\"withoutEnlargement\":false}".into(),
    };
    std::thread::scope(|scope| {
        let work = scope.spawn(|| images.batch(request()).unwrap());
        let mut progress = false;
        while !work.is_finished() {
            if !images.progress().unwrap().is_empty() {
                progress = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let results = work.join().unwrap();
        assert!(progress);
        assert_eq!(results.items[0].path, paths[0]);
        assert!(results.items[0].error.is_some());
        assert!(results.items[1].output.is_some());
        assert!(images.progress().unwrap().is_empty());
    });
}

#[cfg(unix)]
#[test]
fn aliases_and_explicit_links_are_not_overwritten() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let out = base.join("out");
    fs::create_dir(&out).unwrap();
    let first = base.join("Photo.jpg");
    let second = base.join("photo.png");
    let link = base.join("linked.png");
    let bytes = fixture(&first);
    fixture(&second);
    std::os::unix::fs::symlink(&first, &link).unwrap();
    assert!(
        scan(Paths {
            paths: vec![link.clone()]
        })
        .unwrap()[0]
            .error
            .is_some()
    );
    let private = tempfile::tempdir().unwrap();
    let images = Images::new(&private.path().canonicalize().unwrap());
    let result = images
        .batch(BatchInput {
            paths: vec![first.clone(), second, link],
            directory: out,
            overwrite: true,
            config: "{\"format\":\"png\"}".into(),
        })
        .unwrap();
    assert!(result.items.iter().all(|item| item.error.is_some()));
    assert_eq!(fs::read(first).unwrap(), bytes);
}

#[test]
fn centered_image_mark_uses_string_pixels_and_ignores_disabled_offsets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mark.png");
    fixture(&path);
    let base = DynamicImage::new_rgba8(32, 24);
    let config = json!({"watermark":{"enabled":true, "type":"image",
        "position":{"horizontal":"center","vertical":"middle","offsetX":20,"offsetY":20},
        "imageOptions":{"imagePath":path,"width":" 8 ","height":"25%","opacity":1}}});
    let output = effects::apply_overlays(base, &config).unwrap().to_rgba8();
    for (x, y, pixel) in output.enumerate_pixels() {
        assert_eq!(pixel[3] != 0, (12..20).contains(&x) && (9..15).contains(&y));
    }
}

#[test]
fn settings_reopen_checks_current_entitlement_and_preserves_invalid_data() {
    let private = tempfile::tempdir().unwrap();
    let dir = private.path().canonicalize().unwrap();
    let mut images = Images::new(&dir);
    let path = images.file();
    fs::write(&path, b"invalid json").unwrap();
    assert!(images.settings().is_err());
    assert!(
        images
            .save_settings(ImageConfig {
                config: "{}".into()
            })
            .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(), b"invalid json");
    images
        .write_preferences(&Preferences {
            config: json!({"width":32}),
            trial_start: now().unwrap() - TRIAL_SECONDS - 10,
        })
        .unwrap();
    assert_eq!(images.settings().unwrap().trial, "expired");
    images.set_entitlement(|| Ok(true));
    assert_eq!(images.settings().unwrap().trial, "licensed");
    assert_eq!(images.start_trial().unwrap(), "licensed");
    let reopened = Images::new(&dir);
    assert_eq!(reopened.preferences().unwrap().config["width"], 32);
    assert_eq!(reopened.settings().unwrap().trial, "expired");
}

#[cfg(target_os = "macos")]
#[test]
fn only_the_current_preview_can_claim_a_selected_destination_and_retry_its_bytes() {
    use std::{os::unix::fs::PermissionsExt, sync::Arc};
    let root = tempfile::tempdir().unwrap();
    let private = tempfile::tempdir().unwrap();
    let managed = private.path().canonicalize().unwrap();
    let input = root.path().join("sample.png");
    fixture(&input);
    let mut images = Images::new(&managed);
    let preview = || PreviewInput {
        path: input.clone(),
        kind: "basic".into(),
        format: "png".into(),
        config: json!({"width":24,"format":"png"}).to_string(),
    };
    let stale = images.preview(preview()).unwrap().preview_id;
    let id = images.preview(preview()).unwrap().preview_id;
    let export = |path: &Path, generation: &str| Export {
        path: path.to_owned(),
        preview_id: generation.to_owned(),
    };
    let output = root.path().join("output.png");
    let protected = managed.join("output.png");
    let trace = Arc::new(Mutex::new(Vec::new()));
    let events = trace.clone();
    let approved = output.clone();
    let selected = id.clone();
    let retired = Arc::new(Mutex::new(Vec::new()));
    let retired_ids = retired.clone();
    images.destination = Some(PreviewDestination {
        retire: Arc::new(move |id| retired_ids.lock().unwrap().push(id.to_owned())),
        claim: Arc::new(move |path, generation| {
            assert_eq!(generation, selected);
            events
                .lock()
                .unwrap()
                .push(("claim".to_owned(), Vec::new()));
            if path != approved {
                return Ok(None);
            }
            let events = events.clone();
            Ok(Some(Box::new(move |bytes, error| {
                events
                    .lock()
                    .unwrap()
                    .push((error.code.to_string(), bytes.to_vec()));
                Ok(true)
            })))
        }),
    });
    assert!(images.export(export(&output, &stale)).is_err());
    assert!(
        images
            .export(export(&output.with_extension("jpg"), &id))
            .is_err()
    );
    assert!(trace.lock().unwrap().is_empty());
    assert!(images.export(export(&output, &id)).unwrap());
    let bytes = fs::read(&output).unwrap();
    assert_eq!(trace.lock().unwrap().len(), 1);
    assert!(images.export(export(&protected, &id)).is_err());
    assert!(!protected.exists());
    fs::write(&output, "original").unwrap();
    fs::set_permissions(&output, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(images.export(export(&output, &id)).unwrap());
    assert_eq!(fs::read(&output).unwrap(), b"original");
    let events = trace.lock().unwrap();
    assert_eq!(events.len(), 4);
    assert_eq!(events[3], ("permission".into(), bytes));
    drop(events);
    // A conflict noticed by the picker owner aborts even an ordinary save.
    fs::set_permissions(&output, fs::Permissions::from_mode(0o600)).unwrap();
    images.destination.as_mut().unwrap().claim =
        Arc::new(|_, _| Err(Error::new("importConflict", "changed")));
    assert_eq!(
        images.export(export(&output, &id)).unwrap_err().code,
        "importConflict"
    );
    assert_eq!(fs::read(&output).unwrap(), b"original");

    let _next = images.preview(preview()).unwrap();
    assert_eq!(*retired.lock().unwrap(), [stale, id.clone(), id]);
}

#[cfg(target_os = "macos")]
#[test]
fn a_retired_picker_binding_never_falls_back_to_an_unchecked_ordinary_write() {
    use std::sync::{Arc, Weak};
    let root = tempfile::tempdir().unwrap();
    let private = tempfile::tempdir().unwrap();
    let input = root.path().join("source.png");
    let path = root.path().join("destination.png");
    fixture(&input);
    fs::write(&path, "second owner").unwrap();
    let images = Arc::new_cyclic(|weak: &Weak<Images>| {
        let mut images = Images::new(&private.path().canonicalize().unwrap());
        let owner = weak.clone();
        images.destination = Some(PreviewDestination {
            retire: Arc::new(|_| {}),
            claim: Arc::new(move |_, _| {
                // The preview was retired just as the picker was claimed.
                owner.upgrade().unwrap().previews.lock().unwrap().clear();
                Ok(None)
            }),
        });
        images
    });
    let preview_id = images
        .preview(PreviewInput {
            path: input,
            kind: "basic".into(),
            format: "png".into(),
            config: json!({"width":24,"format":"png"}).to_string(),
        })
        .unwrap()
        .preview_id;
    assert!(
        images
            .export(Export {
                path: path.clone(),
                preview_id
            })
            .is_err()
    );
    assert_eq!(fs::read(path).unwrap(), b"second owner");
}
