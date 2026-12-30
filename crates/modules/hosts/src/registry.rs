//! Share the registration itself with the production desktop. Generated
//! documents, leases, CA material and authorizations retain their own roots.
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use std::sync::OnceLock;

fn changed() -> Error {
    Error::new(
        "conflict",
        "The site registry changed. Reload before continuing.",
    )
}

#[cfg(target_os = "macos")]
type Decode = fn(&str) -> Result<Vec<Value>>;

#[cfg(target_os = "macos")]
type Includes = fn(&Path) -> Result<(String, std::collections::BTreeSet<String>)>;

#[cfg(target_os = "macos")]
struct Original {
    profile: PathBuf,
    server: PathBuf,
    identity: String,
    decode: Decode,
    includes: Includes,
}
#[cfg(target_os = "macos")]
struct Binding {
    profile: PathBuf,
    source: Result<Option<Original>>,
}
#[cfg(target_os = "macos")]
static ORIGINAL: OnceLock<Binding> = OnceLock::new();
#[cfg(target_os = "macos")]
const ASSOCIATION: &str = "desktop-registry.json";

#[cfg(target_os = "macos")]
fn exists(path: &Path) -> bool {
    path.is_symlink() || path.try_exists().unwrap_or(true)
}

/// Bind the selected data root before building the service factories. An
/// existing Native document and its per-ID sidecars stay together. Once the
/// original has been selected, its disappearance is never an empty list.
#[cfg(target_os = "macos")]
pub fn bind_desktop_registry(profile: &Path, decode: Decode, includes: Includes) {
    if !flyenv_platform::paths::is_desktop_profile(profile) {
        return;
    }
    ORIGINAL.get_or_init(|| Binding {
        profile: profile.to_owned(),
        source: select_source(profile, decode, includes),
    });
}

#[cfg(target_os = "macos")]
fn select_source(profile: &Path, decode: Decode, includes: Includes) -> Result<Option<Original>> {
    let local = profile.join("hosts");
    let pinned = exists(&local.join(ASSOCIATION));
    if !pinned && exists(&local.join("host.json")) {
        return Ok(None);
    }
    let paths = flyenv_platform::paths::ServerPaths::current()?;
    let server = &paths.server;
    // An inaccessible or redirected RunPath must not lead to a new empty
    // registration that would mask the real one on subsequent launches.
    for path in [&paths.run, server] {
        match path.symlink_metadata() {
            Ok(m) if m.is_dir() && path.canonicalize()? == *path => (),
            Err(e) if !pinned && e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            _ => return Err(changed()),
        }
    }
    if !pinned && !exists(&server.join("host.json")) {
        return Ok(None);
    }
    Ok(Some(Original {
        profile: profile.into(),
        server: server.clone(),
        identity: files::file_id(&server.symlink_metadata()?)?,
        decode,
        includes,
    }))
}

#[cfg(target_os = "macos")]
fn original(root: &Path) -> Result<Option<&'static Original>> {
    let Some(binding) = ORIGINAL.get().filter(|b| b.profile == root) else {
        return Ok(None);
    };
    binding
        .source
        .as_ref()
        .map(Option::as_ref)
        .map_err(|_| changed())
}

#[cfg(target_os = "macos")]
enum Association {
    Verify,
    Pin,
}

#[cfg(target_os = "macos")]
impl Original {
    fn validate(&self, association: Association) -> Result<()> {
        let dir = self.profile.join("hosts");
        let identity = &self.identity;
        if self.server.canonicalize()? != self.server
            || &files::file_id(&self.server.symlink_metadata()?)? != identity
            || exists(&dir.join("host.json"))
            || dir.is_symlink()
        {
            return Err(changed());
        }
        files::checked_private_file(&self.server.join("host.json"), &self.server)?;
        let marker = dir.join(ASSOCIATION);
        let expected = serde_json::json!({"server":self.server,"identity":identity});
        if exists(&marker) {
            files::checked_private_file(&marker, &dir)?;
            let previous: Value = serde_json::from_str(&files::read_config(&marker, &dir)?.text)
                .map_err(|_| changed())?;
            if previous != expected {
                return Err(changed());
            }
        } else if matches!(association, Association::Pin) {
            use std::io::Write;
            // Only called under the Native module lease after validating the rows.
            files::create_private_file(
                &dir,
                ASSOCIATION,
                || self.validate(Association::Verify),
                |file| {
                    file.write_all(expected.to_string().as_bytes())?;
                    file.sync_all()?;
                    Ok(())
                },
            )?;
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn nginx_source(root: &Path) -> Result<Option<(&'static Path, Includes)>> {
    let Some(source) = original(root)? else {
        return Ok(None);
    };
    source.validate(Association::Verify)?;
    Ok(Some((&source.server, source.includes)))
}

pub fn registry_path(root: &Path) -> Result<PathBuf> {
    #[cfg(target_os = "macos")]
    if let Some(source) = original(root)? {
        source.validate(Association::Verify)?;
        return Ok(source.server.join("host.json"));
    }
    Ok(root.join("hosts/host.json"))
}

pub(crate) fn mappings_directory(root: &Path) -> Result<PathBuf> {
    #[cfg(target_os = "macos")]
    if let Some(source) = original(root)? {
        source.validate(Association::Verify)?;
        return Ok(source.server.clone());
    }
    Ok(root.to_owned())
}

pub(crate) fn pin(_root: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    if let Some(source) = original(_root)? {
        source.validate(Association::Pin)?;
    }
    Ok(())
}

/// The wire revision remains the digest of the exact on-disk bytes even
/// when the user's original file is a NodeRSA-encoded registration.
pub fn read_registry(root: &Path) -> Result<(String, Vec<Value>)> {
    let path = registry_path(root)?;
    let dir = path.parent().ok_or_else(changed)?;
    files::checked_private_file(&path, dir)?;
    let doc = files::read_config(&path, dir)?;
    // Plain production files use the writer's size bound. Keep the
    // original decoder's separate backup limit on encoded data.
    let plain =
        || serde_json::from_str::<Vec<Value>>(&doc.text).map_err(|e| Error::new("sites", e));
    #[cfg(target_os = "macos")]
    let rows = match original(root)? {
        Some(source) if !doc.text.trim_start().starts_with('[') => (source.decode)(&doc.text)?,
        _ => plain()?,
    };
    #[cfg(not(target_os = "macos"))]
    let rows = plain()?;
    crate::store::validate_registry_rows(&rows)?;
    Ok((doc.revision, rows))
}
