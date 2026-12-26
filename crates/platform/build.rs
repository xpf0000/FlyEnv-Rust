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
        Command::new("go")
            .current_dir(source)
            .env("CGO_ENABLED", "1")
            .env("GOWORK", "off")
            .env("GOPROXY", "off")
            .env("GOTOOLCHAIN", "local")
            .env("GOFLAGS", "")
            .env("GOOS", "darwin")
            .env(
                "GOARCH",
                if cfg!(target_arch = "aarch64") {
                    "arm64"
                } else {
                    "amd64"
                },
            )
            .args(["build", "-mod=readonly", "-trimpath", "-o"])
            .arg(binary)
            .arg("."),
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

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=FLYENV_DEV_SITE_HELPER_SHA256");
    if env::var("PROFILE").as_deref() != Ok("debug")
        || env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
        || env::var_os("HOST") != env::var_os("TARGET")
        || env::var_os("FLYENV_DEV_SITE_HELPER_SHA256").is_some()
    {
        return;
    }
    let source = Path::new("../../helper-go");
    println!("cargo:rerun-if-changed={}", source.display());
    let Some(output) = env::var_os("OUT_DIR") else {
        println!("cargo:warning=Missing debug build directory for the development Helper");
        return;
    };
    let binary = Path::new(&output).join("flyenv-helper");
    match prepare(source, &binary) {
        Ok(pin) => println!("cargo:rustc-env=FLYENV_BUILT_HELPER_PIN={pin}"),
        Err(e) => {
            println!("cargo:rerun-if-env-changed=PATH");
            println!("cargo:rerun-if-env-changed=HOME");
            // Absence of a Go SDK must not disable read-only use or installed helpers.
            let reason = e.to_string().lines().next().unwrap_or_default().to_owned();
            println!(
                "cargo:warning=Development Helper unavailable. Check Go and helper-go dependencies. {reason}"
            );
        }
    }
}
