//! macOS authorization. Only compiled-in scripts and native operations are accepted.
//! Callers validate their own resources. No shell or script is exposed on the bridge.
use crate::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::{process::Command, time::Duration};

pub mod trust;

const RUN: &str = r#"on run argv
    set cmd to "/usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin /bin/sh -c "
    repeat with arg in argv
        set cmd to cmd & quoted form of (contents of arg) & " "
    end repeat
    do shell script cmd with administrator privileges
end run"#;

fn run(script: &'static str, arguments: &[String]) -> Result<()> {
    let result = isolated_output(
        Command::new("/usr/bin/osascript")
            .current_dir("/")
            .args(["-e", RUN, "--", script, "flyenv"])
            .args(arguments),
        Duration::from_secs(120),
        || Ok(()),
    )?;
    if result.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&result.stderr);
    let code = if message.trim_end().ends_with("(-128)") {
        "cancelled"
    } else {
        "authorization"
    };
    Err(Error::new(code, message.trim()))
}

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

    let resources = std::env::current_exe()?
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| Error::new("install", "Missing application directory"))?
        .join("Resources");
    Ok((resources.join("helper/flyenv-helper"), "production"))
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
    // SAFETY: uid/gid are supplied by the calling OS, never by the UI.
    let role = unsafe { format!("{}:{}", libc::getuid(), libc::getgid()) };
    run(
        include_str!("install-helper.sh"),
        &[
            helper.to_string_lossy().into_owned(),
            role,
            root.to_string_lossy().into_owned(),
            include_str!("helper/flyenv-helper-init.sh").into(),
            include_str!("helper/com.flyenv.helper.plist").into(),
            verification.to_ascii_lowercase(),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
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
