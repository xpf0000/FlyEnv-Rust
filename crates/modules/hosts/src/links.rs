//! Site row actions resolve the current registration before either preview
//! or export. Neither the Finder destination nor the QR payload is arbitrary.
use crate::{CaddyEngine, SiteDraft, Sites};
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result};
use qrcode::{Color, QrCode};
use serde::Deserialize;

#[cfg(any(target_os = "macos", test))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    id: String,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Qr {
    id: String,
    revision: String,
    href: String,
    export: bool,
}

fn changed() -> Error {
    Error::new(
        "conflict",
        "Site registration changed. Refresh the site list.",
    )
}

fn registered(sites: &Sites, id: &str, revision: &str) -> Result<SiteDraft> {
    let snapshot = sites.list()?;
    if snapshot.revision != revision {
        return Err(changed());
    }
    snapshot
        .items
        .into_iter()
        .find(|site| !site.legacy_review && site.id == id)
        .map(|site| site.draft)
        .ok_or_else(changed)
}

// ListTable.vue chooses the running engine or a configured fallback. Verify
// that the exact full URL shown by that row belongs to the same site (#700).
fn primary_href(site: &SiteDraft, expected: &str) -> Result<String> {
    site.check_registration()?;
    let tls = site.use_ssl && !site.cert.as_os_str().is_empty() && !site.key.as_os_str().is_empty();
    let (scheme, default, ports) = if tls {
        (
            "https",
            443,
            [
                site.https_port,
                site.apache_https_port.unwrap_or_default(),
                CaddyEngine::Caddy.https_port(site),
                CaddyEngine::FrankenPhp.https_port(site),
            ],
        )
    } else {
        (
            "http",
            80,
            [
                site.http_port,
                site.apache_port.unwrap_or_default(),
                CaddyEngine::Caddy.http_port(site),
                CaddyEngine::FrankenPhp.http_port(site),
            ],
        )
    };
    let base = format!("{scheme}://{}", site.name);
    ports
        .into_iter()
        .filter(|port| *port != 0)
        .map(|port| {
            if port == default {
                base.clone()
            } else {
                format!("{base}:{port}")
            }
        })
        .find(|href| href == expected)
        .ok_or_else(changed)
}

pub(super) fn qr(sites: &Sites, request: Qr) -> Result<String> {
    let site = registered(sites, &request.id, &request.revision)?;
    let href = primary_href(&site, &request.href)?;
    let code = QrCode::new(href.as_bytes()).map_err(|e| Error::new("qr", e))?;
    // Host/Qrcode/Index.vue uses a one-module margin on both images.
    let size = if request.export { 300 } else { 240 };
    let side = code.width() + 2;
    let mut gray = vec![255; size * size];
    for (i, pixel) in gray.iter_mut().enumerate() {
        let x = (i % size) * side / size;
        let y = (i / size) * side / size;
        if (1..side - 1).contains(&x)
            && (1..side - 1).contains(&y)
            && code[(x - 1, y - 1)] == Color::Dark
        {
            *pixel = 0;
        }
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, size as u32, size as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&gray))
        .map_err(|e| Error::new("qr", e))?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

#[cfg(target_os = "macos")]
fn reveal_root(sites: &Sites, target: &Target) -> Result<std::path::PathBuf> {
    let root = registered(sites, &target.id, &target.revision)?.root;
    if !root.is_absolute() || !root.is_dir() || root.canonicalize()? != root {
        return Err(Error::new("root", "Expected the registered site directory"));
    }
    Ok(root)
}

#[cfg(target_os = "macos")]
pub(super) fn reveal(sites: &Sites, target: Target) -> Result<bool> {
    show_in_finder(reveal_root(sites, &target)?)
}

#[cfg(target_os = "macos")]
pub(super) fn show_in_finder(root: std::path::PathBuf) -> Result<bool> {
    let output = flyenv_platform::command::command_output(
        std::process::Command::new("/usr/bin/open")
            .arg("-R")
            .arg(root),
        std::time::Duration::from_secs(10),
    )?;
    if !output.status.success() {
        return Err(Error::new("open", "Finder could not reveal this item"));
    }
    Ok(true)
}

#[cfg(target_os = "macos")]
pub(crate) fn template_root(sites: &Sites) -> Result<std::path::PathBuf> {
    let path = sites.application_root().join("NginxRewriteTemplate");
    if !path.try_exists()?
        && let Err(err) = std::fs::create_dir(&path)
        && err.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(err.into());
    }
    if !path.is_dir() || path.is_symlink() || path.canonicalize()? != path {
        return Err(Error::new(
            "root",
            "Expected the local Nginx rewrite template directory",
        ));
    }
    Ok(path)
}

#[cfg(target_os = "macos")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RewriteTarget {
    name: Option<String>,
    editor: Option<String>,
    site: Option<crate::store::rewrite::Registration>,
}

#[cfg(target_os = "macos")]
fn rewrite_file(sites: &Sites, name: &str) -> Result<std::path::PathBuf> {
    sites.unregistered_rewrite(name)
}

#[cfg(target_os = "macos")]
pub(super) fn open_templates(sites: &Sites, target: RewriteTarget) -> Result<bool> {
    let mut command = std::process::Command::new("/usr/bin/open");
    if target.site.is_some() || target.name.is_some() {
        match target.editor.as_deref() {
            None => {
                command.arg("-R");
            }
            Some("VSCode") => {
                command.args(["-a", "Visual Studio Code"]);
            }
            Some(app @ ("PhpStorm" | "WebStorm" | "Sublime Text")) => {
                command.args(["-a", app]);
            }
            _ => return Err(Error::new("open", "Unsupported editor")),
        }
        command.arg(match (&target.site, &target.name) {
            (Some(site), None) => sites.open_rewrite(site)?,
            (None, Some(name)) => rewrite_file(sites, name)?,
            _ => return Err(Error::new("open", "Invalid rewrite file target")),
        });
    } else {
        command.arg(template_root(sites)?);
    }
    let output =
        flyenv_platform::command::command_output(&mut command, std::time::Duration::from_secs(10))?;
    if !output.status.success() {
        return Err(Error::new(
            "open",
            "Could not open the requested rewrite file or template directory",
        ));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn template_directory_is_fixed_and_rejects_links() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let path = template_root(&sites).unwrap();
        assert_eq!(path, sites.application_root().join("NginxRewriteTemplate"));
        std::fs::remove_dir(&path).unwrap();
        std::os::unix::fs::symlink(temp.path(), &path).unwrap();
        assert!(template_root(&sites).is_err());
    }

    use serde_json::json;
    use std::{fs, path::Path};

    fn fixture(directory: &Path) -> (Sites, Target) {
        let sites = Sites::open(directory).unwrap();
        let project = directory.join("project");
        fs::create_dir(&project).unwrap();
        let rows = json!([{
            "id": 7, "name": "shop.test", "root": project, "alias": "alias.test",
            "port": {"nginx":80,"apache":8080,"caddy":8081,"frankenphp":8082,
                     "nginx_ssl":443,"apache_ssl":8443,"caddy_ssl":8444}
        }, {"id":8,"name":"pending.test","root":project,"legacyReview":true}]);
        fs::write(directory.join("hosts/host.json"), rows.to_string()).unwrap();
        let revision = sites.list().unwrap().revision;
        (
            sites,
            Target {
                id: "7".into(),
                revision,
            },
        )
    }

    #[test]
    fn qr_encodes_registered_full_url_and_rejects_stale_or_unrelated_targets() {
        let temp = tempfile::tempdir().unwrap();
        let (sites, target) = fixture(&temp.path().canonicalize().unwrap());
        let request = |href: &str, export| Qr {
            id: target.id.clone(),
            revision: target.revision.clone(),
            href: href.into(),
            export,
        };
        for export in [false, true] {
            let image = qr(&sites, request("http://shop.test:8082", export)).unwrap();
            let png = STANDARD
                .decode(image.strip_prefix("data:image/png;base64,").unwrap())
                .unwrap();
            let size = if export { 300_u32 } else { 240 };
            assert_eq!(&png[16..24], size.to_be_bytes().repeat(2));
        }
        let mut site = registered(&sites, &target.id, &target.revision).unwrap();
        for href in [
            "http://shop.test",
            "http://shop.test:8080",
            "http://shop.test:8081",
        ] {
            assert_eq!(primary_href(&site, href).unwrap(), href);
        }
        for href in [
            "http://shop.test:80",
            "http://shop.test:8083",
            "http://alias.test",
            "http://shop.test@other.test",
            "https://shop.test",
            "file:///tmp",
            "http://shop.test/",
        ] {
            assert!(qr(&sites, request(href, false)).is_err(), "{href}");
        }
        // A site can be edited while the card is open. A stale preview is
        // never sufficient authority to generate the download.
        for export in [false, true] {
            let mut stale = request("http://shop.test", export);
            stale.revision = "stale".into();
            assert!(qr(&sites, stale).is_err());
            let mut unrelated = request("http://shop.test", export);
            unrelated.id = "8".into();
            assert!(qr(&sites, unrelated).is_err());
        }
        assert!(registered(&sites, "8", &target.revision).is_err());
        assert!(registered(&sites, "7", "stale").is_err());
        site.use_ssl = true;
        site.cert = "/test.crt".into();
        assert!(primary_href(&site, "https://shop.test").is_err());
        site.key = "/test.key".into();
        assert!(primary_href(&site, "http://shop.test").is_err());
        for href in [
            "https://shop.test",
            "https://shop.test:8443",
            "https://shop.test:8444",
        ] {
            assert_eq!(primary_href(&site, href).unwrap(), href);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "uses the macOS Swift toolchain and Vision barcode detector"]
    fn vision_reads_the_full_href_from_preview_and_export() {
        let temp = tempfile::tempdir().unwrap();
        let (sites, target) = fixture(&temp.path().canonicalize().unwrap());
        let href = "http://shop.test:8082";
        for export in [false, true] {
            let image = qr(
                &sites,
                Qr {
                    id: target.id.clone(),
                    revision: target.revision.clone(),
                    href: href.into(),
                    export,
                },
            )
            .unwrap();
            let file = temp.path().join("site.png");
            fs::write(
                &file,
                STANDARD
                    .decode(image.strip_prefix("data:image/png;base64,").unwrap())
                    .unwrap(),
            )
            .unwrap();
            let output = std::process::Command::new("/usr/bin/swift")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../tests/ui/http-serve-qr.swift"
                ))
                .arg(file)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), href);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn rewrite_files_are_local_and_cannot_redirect_to_another_path() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let (sites, _) = fixture(&root);
        let dir = sites.application_root().join("vhost/rewrite");
        fs::create_dir_all(&dir).unwrap();
        assert!(rewrite_file(&sites, "missing.test").is_err());
        for name in ["shop.test", "SHOP.TEST", "7", "8", "pending.test"] {
            fs::write(dir.join(format!("{name}.conf")), "other registration").unwrap();
            assert!(rewrite_file(&sites, name).is_err());
        }
        let file = dir.join("demo.test.conf");
        fs::write(&file, "").unwrap();
        assert_eq!(rewrite_file(&sites, "demo.test").unwrap(), file);
        assert!(rewrite_file(&sites, "../rewrite/demo.test").is_err());
        std::os::unix::fs::symlink(&file, dir.join("linked.test.conf")).unwrap();
        assert!(rewrite_file(&sites, "linked.test").is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn finder_only_uses_the_registered_directory_and_rejects_redirection() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let (sites, target) = fixture(&root);
        let project = root.join("project");
        assert_eq!(reveal_root(&sites, &target).unwrap(), project);
        assert!(
            serde_json::from_value::<Target>(json!({
                "id":"7","revision":target.revision,"path":root
            }))
            .is_err()
        );
        fs::remove_dir(&project).unwrap();
        std::os::unix::fs::symlink(&root, &project).unwrap();
        assert!(reveal_root(&sites, &target).is_err());
    }
}
