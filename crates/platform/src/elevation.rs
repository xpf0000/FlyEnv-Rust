//! macOS authorization. Only compiled-in scripts and native operations are accepted.
//! Callers validate their own resources. No shell or script is exposed on the bridge.
use crate::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::time::{Duration, Instant};

mod prompt;
pub mod trust;

// Only debug builds accept a development Helper. Neither runtime env nor
// bridge input can nominate an executable or change the pinned digest.
fn installer_source() -> Result<(std::path::PathBuf, &'static str)> {
    #[cfg(debug_assertions)]
    if let Some(pin) = option_env!("FLYENV_DEV_SITE_HELPER_SHA256") {
        let local = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../helper-go/dist/flyenv-helper")
            .canonicalize()?;
        check_development_pin(&local, pin)?;
        return Ok((local, pin));
    }

    #[cfg(debug_assertions)]
    if let Some(pin) = option_env!("FLYENV_BUILT_HELPER_PIN") {
        let local = std::path::Path::new(env!("OUT_DIR")).join("flyenv-helper");
        check_development_pin(&local, pin)?;
        return Ok((local, pin));
    }

    let executable = std::env::current_exe()?;
    let contents = executable
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| Error::new("install", "Missing application directory"))?;
    Ok((production_source(contents)?, "production"))
}

fn production_source(contents: &std::path::Path) -> Result<std::path::PathBuf> {
    let resources = contents.join("Resources");
    let directory = resources.join("helper");
    let binary = directory.join("flyenv-helper");
    // Check links before is_file follows them, including dangling links. The
    // privileged bootstrap repeats this check after authorization.
    if contents.parent().is_some_and(std::path::Path::is_symlink)
        || [
            contents,
            &resources,
            &directory,
            &contents.join("Info.plist"),
            &binary,
        ]
        .iter()
        .any(|path| path.is_symlink())
    {
        return Err(Error::new(
            "helper_signature_invalid",
            "FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:Symlink in installer resource path",
        ));
    }
    Ok(binary)
}

#[cfg(any(debug_assertions, test))]
fn check_development_pin(path: &std::path::Path, pin: &str) -> Result<()> {
    use sha2_11::{Digest, Sha256};
    if pin.len() != 64
        || !pin.bytes().all(|v| v.is_ascii_hexdigit())
        || Sha256::digest(std::fs::read(path)?)
            .iter()
            .enumerate()
            .any(|(i, &byte)| u8::from_str_radix(&pin[2 * i..2 * i + 2], 16) != Ok(byte))
    {
        return Err(Error::new(
            "helperChanged",
            "The local development Helper has changed. Rebuild before authorizing installation.",
        ));
    }
    Ok(())
}

// macOS may deny a privileged subprocess access to a checkout under
// Desktop/Documents. Only the debug build can stage a pinned development
// executable. The privileged installer independently checks its own copy.
#[cfg(any(debug_assertions, test))]
fn stage_development_helper(
    source: &std::path::Path,
    pin: &str,
) -> Result<tempfile::NamedTempFile> {
    let mut staged = tempfile::NamedTempFile::new_in("/private/tmp")?;
    std::io::copy(&mut std::fs::File::open(source)?, staged.as_file_mut())?;
    staged.as_file().sync_all()?;
    check_development_pin(staged.path(), pin)?;
    Ok(staged)
}

pub fn install_helper(root: &std::path::Path) -> Result<()> {
    let _lease = crate::helper::maintenance::Lease::acquire()?;
    // Explicit site enrollment retains its own pre-migration deadline.
    let installer = Installer::prepare(root)?;
    let start = Instant::now();
    prompt::run(&installer, |command| {
        let remaining = Duration::from_secs(120).saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(std::io::Error::from(std::io::ErrorKind::TimedOut));
        }
        isolated_output(command, remaining, || Ok(()))
    })
}

pub(crate) struct Installer {
    helper: String,
    root: String,
    verification: String,
    #[cfg(debug_assertions)]
    _staged: Option<tempfile::NamedTempFile>,
}

impl Installer {
    pub(crate) fn prepare(root: &std::path::Path) -> Result<Self> {
        let root = root.canonicalize()?;
        let (helper, verification) = installer_source()?;
        if !helper.is_file() {
            return Err(Error::new(
                "helperMissing",
                "The signed FlyEnv Helper is missing from the application bundle.",
            ));
        }
        #[cfg(debug_assertions)]
        let staged = (verification != "production")
            .then(|| stage_development_helper(&helper, verification))
            .transpose()?;
        #[cfg(debug_assertions)]
        let helper = staged.as_ref().map_or(helper.as_path(), |file| file.path());
        Ok(Self {
            helper: helper
                .to_str()
                .ok_or_else(|| Error::new("install", "Invalid helper path"))?
                .to_owned(),
            root: root
                .to_str()
                .ok_or_else(|| Error::new("install", "Invalid data root"))?
                .to_owned(),
            verification: verification.to_ascii_lowercase(),
            #[cfg(debug_assertions)]
            _staged: staged,
        })
    }
    pub(crate) fn arguments(&self) -> Vec<String> {
        // SAFETY: uid/gid are supplied by the calling OS, never by the UI.
        let role = unsafe { format!("{}:{}", libc::getuid(), libc::getgid()) };
        [
            "/usr/bin/env",
            "-i",
            "PATH=/usr/bin:/bin:/usr/sbin:/sbin",
            "/bin/sh",
            "-c",
            include_str!("install-helper.sh"),
            "flyenv",
            &self.helper,
            &role,
            &self.root,
            include_str!("helper/flyenv-helper-init.sh"),
            include_str!("helper/com.flyenv.helper.plist"),
            &self.verification,
        ]
        .into_iter()
        .map(String::from)
        .collect()
    }
    pub(crate) fn authorize(&self) -> Result<()> {
        prompt::run(self, crate::command::helper_authorization)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_links_are_signature_errors_before_checking_file_existence() {
        use std::{fs, os::unix::fs::symlink};
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("Native App.app");
        let contents = app.join("Contents");
        let binary = contents.join("Resources/helper/flyenv-helper");
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        assert_eq!(production_source(&contents).unwrap(), binary);
        for link in [
            binary.clone(),
            contents.join("Info.plist"),
            contents.join("Resources/helper"),
            contents.join("Resources"),
            contents.clone(),
            app,
        ] {
            if link.is_dir() {
                fs::remove_dir(&link).unwrap();
            }
            for target in [root.path().join("missing"), root.path().to_owned()] {
                symlink(target, &link).unwrap();
                let err = production_source(&contents).unwrap_err();
                assert_eq!(err.code, "helper_signature_invalid");
                assert!(err.message.ends_with("Symlink in installer resource path"));
                fs::remove_file(&link).unwrap();
            }
        }
    }

    #[test]
    fn temporary_development_source_is_private_pinned_and_removed() {
        use std::os::unix::fs::PermissionsExt;
        let file = tempfile::NamedTempFile::new().unwrap();
        let pin = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let copy = stage_development_helper(file.path(), pin).unwrap();
        let path = copy.path().to_owned();
        assert_eq!(path.parent(), Some(std::path::Path::new("/private/tmp")));
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        std::fs::write(file.path(), b"modified").unwrap();
        assert!(stage_development_helper(file.path(), pin).is_err());
        check_development_pin(&path, pin).unwrap();
        drop(copy);
        assert!(!path.exists());
    }

    #[test]
    fn development_installation_rejects_changed_bytes_and_empty_pins() {
        #[cfg(debug_assertions)]
        if option_env!("FLYENV_DEV_SITE_HELPER_SHA256").is_some()
            || option_env!("FLYENV_BUILT_HELPER_PIN").is_some()
        {
            assert_ne!(installer_source().unwrap().1, "production");
        }
        let file = tempfile::NamedTempFile::new().unwrap();
        let pin = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        check_development_pin(file.path(), pin).unwrap();
        check_development_pin(file.path(), &pin.to_uppercase()).unwrap();
        assert!(check_development_pin(file.path(), "").is_err());
        std::fs::write(file.path(), b"changed").unwrap();
        assert!(check_development_pin(file.path(), pin).is_err());
    }
}
