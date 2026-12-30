//! The signed applet owns the native macOS authorization dialog. The renderer
//! cannot supply AppleScript, a shell command or an authorization profile.
use super::Installer;
use flyenv_shared::{Error, Result};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

const RELEASE: &str = concat!(
    r#"=identifier "com.flyenv.native.poc.helper-prompt" and info[FlyEnvHelperAuthorization] = "production" "#,
    "and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] ",
    "and certificate leaf[field.1.2.840.113635.100.6.1.13] ",
    r#"and certificate leaf[subject.OU] = "956BZQ2F2P""#,
);

fn rejected(reason: &str) -> Error {
    Error::new(
        "helper_signature_invalid",
        format!("FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:{reason}"),
    )
}

fn executable(bundle: &Path) -> Result<PathBuf> {
    if bundle.parent().is_some_and(Path::is_symlink)
        || bundle.is_symlink()
        || [
            "Contents",
            "Contents/Info.plist",
            "Contents/MacOS",
            "Contents/MacOS/applet",
            "Contents/Resources",
            "Contents/Resources/applet.icns",
            "Contents/Resources/Scripts",
            "Contents/Resources/Scripts/main.scpt",
            "Contents/_CodeSignature",
            "Contents/_CodeSignature/CodeResources",
        ]
        .iter()
        .any(|part| bundle.join(part).is_symlink())
    {
        return Err(rejected("Symlink in Helper authorization resources"));
    }
    let path = bundle.join("Contents/MacOS/applet");
    if !path.is_file() {
        return Err(rejected("The FlyEnv authorization applet is missing."));
    }
    Ok(path)
}

fn location(installer: &Installer) -> Result<(PathBuf, String)> {
    #[cfg(debug_assertions)]
    if installer.verification != "production" {
        let bundle = Path::new(env!("OUT_DIR")).join("FlyEnv.app");
        let pin = option_env!("FLYENV_BUILT_PROMPT_PIN")
            .ok_or_else(|| rejected("The development authorization applet was not built."))?;
        super::check_development_pin(&executable(&bundle)?, pin)?;
        // Only validated, compile-time hexadecimal digests reach this point.
        let requirement = format!(
            r#"=identifier "com.flyenv.native.poc.helper-prompt" and info[FlyEnvHelperAuthorization] = "{}""#,
            installer.verification
        );
        return Ok((bundle, requirement));
    }
    let contents = Path::new(&installer.helper)
        .ancestors()
        .nth(3)
        .ok_or_else(|| rejected("Missing application directory"))?;
    Ok((contents.join("Helpers/FlyEnv.app"), RELEASE.to_owned()))
}

pub(super) fn run(
    installer: &Installer,
    mut launch: impl FnMut(&mut Command) -> std::io::Result<Output>,
) -> Result<()> {
    let (bundle, requirement) = location(installer)?;
    let program = executable(&bundle)?;
    let verification = launch(
        Command::new("/usr/bin/codesign")
            .current_dir("/")
            .args([
                "--verify",
                "--strict",
                "--deep",
                "--all-architectures",
                "-R",
                &requirement,
            ])
            .arg(&bundle),
    )?;
    if !verification.status.success() {
        return Err(rejected(&format!(
            "Invalid FlyEnv authorization applet. {}",
            String::from_utf8_lossy(&verification.stderr).trim()
        )));
    }
    let result = launch(
        Command::new(program)
            .current_dir("/")
            .args([&installer.helper, &installer.root]),
    )?;
    receipt(&result)
}

fn receipt(result: &Output) -> Result<()> {
    if !result.status.success() {
        return Err(Error::new(
            "authorization",
            String::from_utf8_lossy(&result.stderr).trim(),
        ));
    }
    if result.stdout.is_empty() {
        return Err(Error::new("cancelled", "User cancelled"));
    }
    let data = String::from_utf8_lossy(&result.stdout);
    let invalid = || Error::new("authorization", "Invalid Helper authorization result");
    let (raw, message) = data.split_once('\n').ok_or_else(invalid)?;
    let status = raw.parse::<i32>().map_err(|_| invalid())?;
    if status == 0 {
        return if message.is_empty() {
            Ok(())
        } else {
            Err(invalid())
        };
    }
    // Only the caught error is inspected. The installer text contains every
    // marker and must never be considered a diagnostic.
    Err(Error::new(
        installer_code(message),
        message.trim().replace('\r', "\n"),
    ))
}

// AppHelper.ts takes the first syntactically valid marker, then checks
// the original spelling of its code against a case-sensitive allowlist.
fn installer_code(message: &str) -> &'static str {
    const PREFIX: &str = "flyenv_helper_install_error:";
    const CODES: [&str; 7] = [
        "helper_binary_missing",
        "helper_signature_invalid",
        "helper_version_mismatch",
        "helper_acl_invalid",
        "helper_task_invalid",
        "helper_task_start_failed",
        "helper_execution_failed",
    ];
    for (start, _) in message.to_ascii_lowercase().match_indices(PREFIX) {
        let Some((code, _)) = message[start + PREFIX.len()..].split_once(':') else {
            break;
        };
        if !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_') {
            return CODES
                .into_iter()
                .find(|known| *known == code)
                .unwrap_or("helper_execution_failed");
        }
    }
    "helper_execution_failed"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{fs::symlink, process::ExitStatusExt};

    fn output(status: i32, data: &str) -> Output {
        Output {
            status: std::process::ExitStatus::from_raw(status << 8),
            stdout: data.as_bytes().to_owned(),
            stderr: b"applet diagnostic".to_vec(),
        }
    }

    #[test]
    fn cancellation_exit_and_installer_diagnostics_are_independent() {
        assert!(receipt(&output(0, "0\n")).is_ok());
        assert_eq!(receipt(&output(0, "")).unwrap_err().code, "cancelled");
        assert_eq!(receipt(&output(1, "")).unwrap_err().code, "authorization");
        for data in ["0", "0\nfailure", "bad\n"] {
            assert_eq!(receipt(&output(0, data)).unwrap_err().code, "authorization");
        }
        assert_eq!(
            receipt(&output(0, "1\nshell failed (-128)"))
                .unwrap_err()
                .code,
            "helper_execution_failed"
        );
        for code in [
            "helper_signature_invalid",
            "helper_version_mismatch",
            "helper_acl_invalid",
        ] {
            let marker = format!("FLYENV_HELPER_INSTALL_ERROR:{code}:message (1)");
            let err = receipt(&output(0, &format!("19\ndiagnostic\r{marker}"))).unwrap_err();
            assert_eq!(err.code, code);
            assert_eq!(err.message, format!("diagnostic\n{marker}"));
        }
    }

    #[test]
    fn only_the_first_well_formed_installer_marker_counts() {
        let signature = "FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:later";
        for code in [
            "helper_binary_missing",
            "helper_signature_invalid",
            "helper_version_mismatch",
            "helper_acl_invalid",
            "helper_task_invalid",
            "helper_task_start_failed",
            "helper_execution_failed",
        ] {
            let detail = format!("中文\nflyenv_helper_install_error:{code}:first\n{signature}");
            let error = receipt(&output(0, &format!("19\n{detail}"))).unwrap_err();
            assert_eq!(error.code, code);
            assert_eq!(error.message, detail);
        }
        for marker in ["helper_new", "HELPER_ACL_INVALID", "elevation_cancelled"] {
            let data = format!("1\nFLYENV_HELPER_INSTALL_ERROR:{marker}:x\n{signature}");
            assert_eq!(
                receipt(&output(0, &data)).unwrap_err().code,
                "helper_execution_failed"
            );
        }
        let data = format!("1\nFLYENV_HELPER_INSTALL_ERROR:bad-code:x\n{signature}");
        assert_eq!(
            receipt(&output(0, &data)).unwrap_err().code,
            "helper_signature_invalid"
        );
    }

    #[test]
    fn only_the_signed_nested_applet_can_open_and_only_with_two_paths() {
        let temp = tempfile::tempdir().unwrap();
        let contents = temp.path().join("FlyEnv's App.app/Contents");
        let app = contents.join("Helpers/FlyEnv.app");
        let program = app.join("Contents/MacOS/applet");
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::write(&program, b"test").unwrap();
        let installer = Installer {
            helper: contents
                .join("Resources/helper/flyenv-helper")
                .to_str()
                .unwrap()
                .to_owned(),
            root: "/private/tmp/FlyEnv data's\n测试".to_owned(),
            verification: "production".to_owned(),
            #[cfg(debug_assertions)]
            _staged: None,
        };
        let mut count = 0;
        run(&installer, |command| {
            let args = command.get_args().collect::<Vec<_>>();
            count += 1;
            if count == 1 {
                assert_eq!(command.get_program(), "/usr/bin/codesign");
                assert!(args.contains(&std::ffi::OsStr::new(RELEASE)));
                assert_eq!(args.last().copied(), Some(app.as_os_str()));
                return Ok(output(0, ""));
            }
            assert_eq!(command.get_program(), program.as_os_str());
            assert_eq!(args, [installer.helper.as_str(), installer.root.as_str()]);
            Ok(output(0, "0\n"))
        })
        .unwrap();
        assert_eq!(count, 2);
        let denied = run(&installer, |command| {
            assert_eq!(command.get_program(), "/usr/bin/codesign");
            Ok(output(1, ""))
        })
        .unwrap_err();
        assert_eq!(denied.code, "helper_signature_invalid");
        symlink(temp.path().join("missing"), app.join("Contents/Resources")).unwrap();
        let invalid = run(&installer, |_| panic!("never launch from a link")).unwrap_err();
        assert_eq!(invalid.code, "helper_signature_invalid");
    }

    #[cfg(debug_assertions)]
    #[test]
    fn development_prompt_signature_binds_its_executable_and_profile() {
        // Verify the real applet and substitute only the actual prompt. Never
        // start an installer or request administrator authorization in tests.
        if option_env!("FLYENV_BUILT_HELPER_PIN").is_none() {
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let installer = Installer::prepare(root.path()).unwrap();
        assert!(option_env!("FLYENV_BUILT_PROMPT_PIN").is_some());
        let mut called = false;
        run(&installer, |command| {
            if command.get_program() == "/usr/bin/codesign" {
                return command.env_clear().output();
            }
            called = true;
            assert!(Path::new(command.get_program()).ends_with("FlyEnv.app/Contents/MacOS/applet"));
            assert_eq!(command.get_args().count(), 2);
            Ok(output(0, "0\n"))
        })
        .unwrap();
        assert!(called);
    }
}
