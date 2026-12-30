//! Node service discovery follows Node/index.ts and Version.ts. Project
//! execution still independently checks the bound executable and version.
use flyenv_platform::{discovery::version_components, scan::ScanPermit};
use flyenv_shared::{Error, Result};
use std::{io, path::Path, process::Command, time::Duration};

fn banner(text: &str) -> Option<String> {
    // Capture the first v followed by two to five numeric components. Wrappers
    // can add a prefix, build identifier or prerelease suffix to the line.
    text.split('v').skip(1).find_map(|tail| {
        let digits = tail
            .split(|c: char| c != '.' && !c.is_ascii_digit())
            .next()?;
        let version = digits
            .split('.')
            .take(5)
            .take_while(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(".");
        version_components(&version).map(|_| version)
    })
}

pub(super) fn installed_version(permit: &ScanPermit<'_>, bin: &Path) -> Result<String> {
    let mut command = Command::new(bin);
    if let Some(dir) = bin.parent() {
        command.current_dir(dir);
    }
    let mut output = permit.command_output(command.arg("-v"), Duration::from_secs(5))?;
    if !output.status.success() {
        // Preserve the missing-file classification if a scan raced an uninstall.
        bin.metadata()?;
        let name = bin.file_name().unwrap_or_default().to_string_lossy();
        let mut reason = format!("./{name} -v");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        for stream in [stdout.trim_end(), stderr.trim_end()] {
            if !stream.is_empty() {
                reason.push('\n');
                reason.push_str(stream);
            }
        }
        return Err(io::Error::other(format!("{reason}\n{}", output.status)).into());
    }
    // Version.ts matches the Node pattern on the concatenated streams.
    output.stdout.append(&mut output.stderr);
    let text = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    banner(&text).ok_or_else(|| Error::new("version", text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_banner_accepts_node_wrappers_but_requires_a_dotted_release() {
        for (text, expected) in [
            ("v24.14.0\r\n", Some("24.14.0")),
            ("wrapper: v20.11+build.8", Some("20.11")),
            ("v1.2.3.4.5.6", Some("1.2.3.4.5")),
            ("v1 test\nv22.14.0-rc1", Some("22.14.0")),
            ("22.23.3", None),
            ("v12.", None),
            ("libsimdjson.34.dylib", None),
        ] {
            assert_eq!(banner(text).as_deref(), expected, "{text}");
        }
    }
}
