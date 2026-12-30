//! Make the macOS debug runner self-contained for site Helper installation.
//! Build as the developer, offline. Administrator authorization happens only
//! when the user requests it, and the root-private copy must match these bytes.
use std::{env, io, path::Path, process::Command};

fn checked(command: &mut Command) -> io::Result<Vec<u8>> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    Ok(output.stdout)
}

fn prepare(source: &Path, binary: &Path) -> io::Result<String> {
    checked(
        Command::new("/bin/sh")
            .current_dir(source)
            .env("GOWORK", "off")
            .env("GOPROXY", "off")
            .env("GOTOOLCHAIN", "local")
            .env("GOFLAGS", "")
            .arg("build-darwin.sh")
            .arg(if cfg!(target_arch = "aarch64") {
                "arm64"
            } else {
                "amd64"
            })
            .arg(binary),
    )?;
    checked(
        Command::new("/usr/bin/codesign")
            .args([
                "--force",
                "--sign",
                "-",
                "--timestamp=none",
                "--identifier",
                "flyenv-helper",
            ])
            .arg(binary),
    )?;
    digest(binary)
}

fn digest(binary: &Path) -> io::Result<String> {
    let digest = checked(
        Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(binary),
    )?;
    let hex = String::from_utf8_lossy(&digest);
    hex.split_whitespace()
        .next()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other("missing Helper digest"))
}

fn prepare_prompt(output: &Path, helper_pin: &str) -> io::Result<String> {
    for file in [
        "src/elevation/prompt/build.sh",
        "src/elevation/prompt/main.applescript",
        "src/elevation/prompt/Icon.icns",
        "src/install-helper.sh",
        "src/helper/flyenv-helper-init.sh",
        "src/helper/com.flyenv.helper.plist",
    ] {
        println!("cargo:rerun-if-changed={file}");
    }
    let bundle = output.join("FlyEnv.app");
    if bundle.is_dir() && !bundle.is_symlink() {
        // OUT_DIR persists between rebuilds. Never modify a source application.
        std::fs::remove_dir_all(&bundle)?;
    }
    checked(
        Command::new("/bin/sh")
            .arg("src/elevation/prompt/build.sh")
            .arg(&bundle)
            .arg(helper_pin.to_ascii_lowercase()),
    )?;
    digest(&bundle.join("Contents/MacOS/applet"))
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=FLYENV_DEV_SITE_HELPER_SHA256");
    if env::var("PROFILE").as_deref() != Ok("debug")
        || env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
        || env::var_os("HOST") != env::var_os("TARGET")
    {
        return;
    }
    let Some(output) = env::var_os("OUT_DIR") else {
        println!("cargo:warning=Missing debug build directory for the development Helper");
        return;
    };
    let output = Path::new(&output);
    let helper_pin = if let Ok(pin) = env::var("FLYENV_DEV_SITE_HELPER_SHA256") {
        pin
    } else {
        let source = Path::new("../../helper-go");
        println!("cargo:rerun-if-changed={}", source.display());
        match prepare(source, &output.join("flyenv-helper")) {
            Ok(pin) => {
                println!("cargo:rustc-env=FLYENV_BUILT_HELPER_PIN={pin}");
                pin
            }
            Err(e) => {
                println!("cargo:rerun-if-env-changed=PATH");
                println!("cargo:rerun-if-env-changed=HOME");
                // A missing SDK must not disable read-only use or installed helpers.
                let reason = e.to_string().lines().next().unwrap_or_default().to_owned();
                println!(
                    "cargo:warning=Development Helper unavailable. Check Go and helper-go dependencies. {reason}"
                );
                return;
            }
        }
    };
    match prepare_prompt(output, &helper_pin) {
        Ok(pin) => println!("cargo:rustc-env=FLYENV_BUILT_PROMPT_PIN={pin}"),
        Err(e) => {
            let reason = e.to_string().lines().next().unwrap_or_default().to_owned();
            println!("cargo:warning=Development Helper authorization applet unavailable. {reason}");
        }
    }
}
