//! Java/index.ts reads the quoted release from -version on either stream.
//! A legacy underscore marks the update number, outside the displayed version.
use flyenv_platform::java::release_order;
use flyenv_shared::{Error, Result};
use std::process::Output;

pub(super) fn version(output: Output) -> Result<String> {
    if output.status.success() {
        let text = flyenv_platform::discovery::windows::version_output(output);
        let text = String::from_utf8_lossy(&text.stdout);
        for (start, _) in text.match_indices('"') {
            let Some((release, _)) = text[start + 1..].split_once(['"', '_']) else {
                continue;
            };
            if release.len() > 1
                && release.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && release_order(release).is_some()
            {
                return Ok(release.into());
            }
        }
    }
    Err(Error::new(
        "java",
        "Expected the version of a usable Java installation",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::ExitStatus;
    fn parse(stdout: &str, stderr: &str) -> Result<String> {
        version(Output {
            status: ExitStatus::default(),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        })
    }

    #[test]
    fn original_windows_release_field_keeps_the_first_numeric_version() {
        assert_eq!(parse("", "java version \"1.8.0_382\"").unwrap(), "1.8.0");
        assert_eq!(
            parse("vendor build \"21.0.1\"\r\n", "openjdk version \"22\"").unwrap(),
            "21.0.1"
        );
        assert_eq!(parse("", "openjdk version \"17\"").unwrap(), "17");
        assert!(parse("java version \"1.8.0", "").is_err());
        assert!(parse("vendor version \"21-ea\"", "").is_err());
        assert!(parse("java version \"17..5\"", "").is_err());
    }
}
