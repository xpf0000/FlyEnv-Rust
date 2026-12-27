//! A LaunchDaemon has no graphical authorization session. After the Helper
//! imported the exact public certificate, Security can request the remaining
//! admin authorization from the desktop app. Never replace an explicit policy.
use crate::command::isolated_file_input;
use core_foundation::{
    array::CFArrayRef,
    base::{CFAllocatorRef, CFRelease, CFType, CFTypeRef, TCFType},
    data::{CFData, CFDataRef},
};
use flyenv_shared::{Error, Result};
use std::{
    io::{Seek, Write},
    process::Command,
    ptr,
    time::Duration,
};

const AUTHORIZE_ROOT: &str = r#"// Only Security.framework can request this admin authorization. The Helper
// already imported the public root. Never re-add it or alter another keychain.
ObjC.import("Foundation")
ObjC.import("Security")

const data = $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile
if (!Number(data.length) || Number(data.length) > 262144) throw Error("Invalid certificate size")
const cert = $.SecCertificateCreateWithData(null, data)
if (ObjC.castRefToObject(cert).isNil() ||
    !$.CFEqual(ObjC.castRefToObject($.SecCertificateCopyData(cert)), data) ||
    ObjC.unwrap(ObjC.castRefToObject($.SecCertificateCopySubjectSummary(cert))) !== "FlyEnv-Root-CA") {
  throw Error("Invalid FlyEnv root certificate")
}
for (const domain of [$.kSecTrustSettingsDomainUser, $.kSecTrustSettingsDomainAdmin]) {
  const status = Number($.SecTrustSettingsCopyTrustSettings(cert, domain, Ref()))
  if (status !== Number($.errSecItemNotFound) && status !== Number($.errSecNoTrustSettings)) {
    throw Error("Preserving existing macOS trust settings (" + status + ")")
  }
}

// A JavaScript null can bridge to NSNull. Use an explicit trustRoot result,
// as security add-trusted-cert -d -r trustRoot does.
const rule = $.NSDictionary.dictionaryWithObjectForKey(
  $.NSNumber.numberWithInt(Number($.kSecTrustSettingsResultTrustRoot)),
  $($.kSecTrustSettingsResult)
)
const result = Number($.SecTrustSettingsSetTrustSettings(cert, $.kSecTrustSettingsDomainAdmin, rule))
if (result !== 0) throw Error("SecTrustSettingsSetTrustSettings (" + result + ")")
"#;

const USER: u32 = 0;
const ADMIN: u32 = 1;
const ITEM_NOT_FOUND: i32 = -25300;
const NO_TRUST_SETTINGS: i32 = -25263;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecCertificateCreateWithData(allocator: CFAllocatorRef, data: CFDataRef) -> CFTypeRef;
    fn SecTrustSettingsCopyTrustSettings(
        cert: CFTypeRef,
        domain: u32,
        settings: *mut CFArrayRef,
    ) -> i32;
}

fn status_error(code: i32) -> Error {
    Error::new(
        "certificateTrust",
        format!("macOS certificate trust settings (OSStatus {code})"),
    )
}

pub fn check_unconfigured(der: &[u8]) -> Result<()> {
    let data = CFData::from_buffer(der);
    // SAFETY: data outlives the call. A non-null Create result is owned by us.
    let cert = unsafe {
        let cert = SecCertificateCreateWithData(ptr::null(), data.as_concrete_TypeRef());
        if cert.is_null() {
            return Err(Error::new("certificateTrust", "Invalid public certificate"));
        }
        CFType::wrap_under_create_rule(cert)
    };
    for domain in [USER, ADMIN] {
        let mut settings = ptr::null();
        // SAFETY: cert is a retained SecCertificate, settings is an out parameter.
        let code = unsafe {
            SecTrustSettingsCopyTrustSettings(cert.as_CFTypeRef(), domain, &mut settings)
        };
        match code {
            ITEM_NOT_FOUND | NO_TRUST_SETTINGS => {}
            0 => {
                if !settings.is_null() {
                    // SAFETY: Copy returned a retained array.
                    unsafe { CFRelease(settings.cast()) };
                }
                return Err(Error::new(
                    "certificateTrust",
                    "Existing macOS trust settings were preserved",
                ));
            }
            _ => return Err(status_error(code)),
        }
    }
    Ok(())
}

/// The daemon cannot display the system authorization sheet and a development
/// host may have no code identity for authd. Run a fixed Security.framework
/// call in the user's session. The script takes no arguments or source paths.
pub fn authorize_root(der: &[u8]) -> Result<()> {
    check_unconfigured(der)?;
    request_authorization(der)
}

fn request_authorization(der: &[u8]) -> Result<()> {
    let mut snapshot = tempfile::tempfile()?;
    snapshot.write_all(der)?;
    snapshot.rewind()?;
    let output = isolated_file_input(
        Command::new("/usr/bin/osascript")
            .current_dir("/")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LANG", "C")
            .args(["-l", "JavaScript", "-e", AUTHORIZE_ROOT]),
        &snapshot,
        Duration::from_secs(120),
    )?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    let kind = if message.contains("SecTrustSettingsSetTrustSettings (-128)") {
        "cancelled"
    } else {
        "certificateTrust"
    };
    Err(Error::new(kind, message.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_der_never_reaches_authorization() {
        assert!(check_unconfigured(b"invalid").is_err());
        let err = request_authorization(b"invalid").unwrap_err();
        assert!(
            err.message.contains("Invalid FlyEnv root certificate"),
            "{err}"
        );
        let err = request_authorization(&[]).unwrap_err();
        assert!(err.message.contains("Invalid certificate size"), "{err}");
    }
}
