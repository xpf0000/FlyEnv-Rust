use super::*;

const GROOVY: &str = "android/app/build.gradle";
const KTS: &str = "android/app/build.gradle.kts";
const IOS: &str = "ios/Runner.xcodeproj/project.pbxproj";
const MACOS: &str = "macos/Runner.xcodeproj/project.pbxproj";
const APP_INFO: &str = "macos/Runner/Configs/AppInfo.xcconfig";
const XC_ID: &str =
    r#"(?m)^[ \t]*PRODUCT_BUNDLE_IDENTIFIER[ \t]*=[ \t]*("[^"\r\n]+"|[^ \t\r\n;/]+)"#;
const WEB: &str = "web/manifest.json";
const PBX: &str = r"PRODUCT_BUNDLE_IDENTIFIER\s*=\s*([^;]+);";

fn pattern(raw: &str) -> Result<Regex> {
    Regex::new(raw).map_err(|e| Error::new("pattern", e))
}

pub(super) fn paths(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = vec![PUBSPEC, GROOVY, KTS, IOS, MACOS, APP_INFO, WEB]
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    for variant in ["main", "debug", "profile"] {
        paths.push(format!("android/app/src/{variant}/AndroidManifest.xml").into());
    }
    let entry = pattern(r"(?i)(MainActivity|MainApplication)\.(kt|java)$")?;
    for lang in ["java", "kotlin"] {
        let root = dir.join("android/app/src/main").join(lang);
        if !exists(&root)? {
            continue;
        }
        let mut pending = vec![root];
        while let Some(parent) = pending.pop() {
            for item in fs::read_dir(parent)? {
                let item = item?;
                let ty = item.file_type()?;
                if ty.is_symlink() {
                    return Err(Error::new("ownership", item.path().display()));
                }
                if ty.is_dir() {
                    pending.push(item.path())
                } else if ty.is_file() && entry.is_match(&item.file_name().to_string_lossy()) {
                    paths.push(
                        item.path()
                            .strip_prefix(dir)
                            .map_err(|err| Error::new("path", err))?
                            .to_owned(),
                    );
                }
            }
        }
    }
    paths.sort();
    Ok(paths)
}

pub(super) fn sanitize(raw: &str) -> String {
    raw.trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn bundle(raw: &str, org: &str, project: &str) -> String {
    let id = raw
        .trim()
        .split('.')
        .filter(|s| !s.is_empty())
        .map(sanitize)
        .collect::<Vec<_>>()
        .join(".");
    if id.contains('.') {
        return id;
    }
    let org = org
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect::<String>()
        .to_ascii_lowercase();
    let org = org.trim_end_matches('.');
    let org = if org.is_empty() { "com.example" } else { org };
    let tail = if id.is_empty() { project } else { &id };
    format!("{org}.{tail}")
}

pub(super) fn packages(snapshot: &Snapshot) -> Result<PackageNames> {
    let pbx = pattern(PBX)?;
    let first = |re: &Regex, text: Option<&str>| {
        text.and_then(|s| re.captures(s))
            .and_then(|m| m.get(1))
            .map(|m| m.as_str().trim().trim_matches('"').to_owned())
            .unwrap_or_default()
    };
    let app_id = |path| {
        snapshot
            .text(path)
            .and_then(|text| {
                pbx.captures_iter(text)
                    .map(|m| m[1].trim().trim_matches('"').to_owned())
                    .find(|id| !id.ends_with(".RunnerTests") && !id.contains('$'))
            })
            .unwrap_or_default()
    };
    let desktop = first(&pattern(XC_ID)?, snapshot.text(APP_INFO));
    let gradle = pattern(r#"applicationId\s*(?:=\s*)?['"]([^'"]+)['"]"#)?;
    let web = snapshot
        .text(WEB)
        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
        .and_then(|m| m["name"].as_str().map(str::to_owned))
        .unwrap_or_default();
    Ok(PackageNames {
        android: first(
            &gradle,
            snapshot.text(KTS).or_else(|| snapshot.text(GROOVY)),
        ),
        ios: app_id(IOS),
        desktop: if desktop.is_empty() {
            app_id(MACOS)
        } else {
            desktop
        },
        web,
    })
}

fn update(
    rel: &Path,
    text: &str,
    packages: &PackageNames,
    previous: &PackageNames,
) -> Result<String> {
    let android = &packages.android;
    let next = match rel.to_str().unwrap_or_default() {
        GROOVY | KTS => {
            let sep = if rel == Path::new(KTS) { " = " } else { " " };
            pattern(r#"\b(applicationId|namespace)\s*(?:=\s*)?['"][^'"]+['"]"#)?
                .replace_all(text, format!("$1{sep}\"{android}\""))
                .into_owned()
        }
        IOS | MACOS | APP_INFO => {
            let (old, new) = if rel == Path::new(IOS) {
                (&previous.ios, &packages.ios)
            } else {
                (&previous.desktop, &packages.desktop)
            };
            if old.is_empty() || old.contains('$') {
                return Ok(text.to_owned());
            }
            let re = pattern(if rel == Path::new(APP_INFO) {
                XC_ID
            } else {
                PBX
            })?;
            re.replace_all(text, |m: &regex::Captures<'_>| {
                let id = m[1].trim().trim_matches('"');
                if id == old || id.strip_suffix(".RunnerTests") == Some(old.as_str()) {
                    m[0].replacen(old, new, 1)
                } else {
                    m[0].to_owned()
                }
            })
            .into_owned()
        }
        WEB if !packages.web.is_empty() => {
            let mut manifest: serde_json::Value =
                serde_json::from_str(text).map_err(|e| Error::new("manifest", e))?;
            if !manifest.is_object() {
                return Err(Error::new("manifest", WEB));
            }
            manifest["name"] = json!(packages.web);
            if manifest["short_name"].as_str().is_none_or(str::is_empty) {
                manifest["short_name"] = json!(packages.web);
            }
            serde_json::to_string_pretty(&manifest).map_err(|e| Error::new("manifest", e))?
        }
        _ if rel.ends_with("AndroidManifest.xml") => {
            pattern(r#"(android:name\s*=\s*")[^"]*MainActivity""#)?
                .replace_all(text, r#"$1.MainActivity""#)
                .into_owned()
        }
        _ if rel.extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("kt") || ext.eq_ignore_ascii_case("java")
        }) =>
        {
            let suffix = if rel
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("java"))
            {
                ";"
            } else {
                ""
            };
            let line = pattern(r"(?m)^([ \t]*package[ \t]+)[a-zA-Z0-9_.]+[ \t]*;?")?;
            if line.is_match(text) {
                line.replace(text, format!("${{1}}{android}{suffix}"))
                    .into_owned()
            } else {
                format!("package {android}{suffix}\n\n{text}")
            }
        }
        _ => return Ok(text.to_owned()),
    };
    Ok(next)
}

pub(super) fn sync(
    dir: &Path,
    snapshot: &Snapshot,
    settings: &Settings,
    name: &str,
    result: &mut Applied,
) {
    let previous = match packages(snapshot) {
        Ok(ids) => ids,
        Err(e) => {
            result.warnings.push(e.message);
            return;
        }
    };
    let raw = &settings.package_names;
    let normalize = |s: &str| bundle(s, &settings.org_name, name);
    // Flutter already derived an Apple identifier from the template name.
    // Android's underscore normalization would invalidate it on an unrelated edit.
    let mut apple = |input: &str, old: &str, platform: &str| {
        let value = input.trim();
        if value.is_empty() || value == old {
            return old.to_owned();
        }
        let candidate = if value.contains('.') {
            value.to_owned()
        } else {
            let org = settings.org_name.trim().trim_end_matches('.');
            format!(
                "{}.{value}",
                if org.is_empty() { "com.example" } else { org }
            )
        };
        if candidate.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }) {
            candidate
        } else {
            result
                .warnings
                .push(format!("Invalid {platform} bundle identifier. Kept {old}"));
            old.to_owned()
        }
    };
    let packages = PackageNames {
        android: if !previous.android.is_empty() && raw.android == previous.android {
            previous.android.clone()
        } else {
            normalize(&raw.android)
        },
        ios: apple(&raw.ios, &previous.ios, "iOS"),
        desktop: apple(&raw.desktop, &previous.desktop, "macOS"),
        web: raw.web.trim().into(),
    };
    for (rel, file) in &snapshot.files {
        if rel == Path::new(PUBSPEC) {
            continue;
        }
        let saved = update(rel, &file.text, &packages, &previous).and_then(|next| {
            if next == file.text {
                return Ok(false);
            }
            save_private_config(&file.path, dir, &next, &file.revision)?;
            Ok(true)
        });
        match saved {
            Ok(true) => result.logs.push(format!("Updated {}", rel.display())),
            Ok(false) => {}
            Err(e) => result.warnings.push(format!("{}: {e}", rel.display())),
        }
    }
}
