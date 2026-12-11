use sha2::{Digest, Sha256};

pub(super) fn fingerprint() -> Option<String> {
    let raw = platform_id()?;
    let normalized: String = raw
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    (!normalized.is_empty()).then(|| format!("{:x}", Sha256::digest(normalized)))
}

#[cfg(target_os = "macos")]
fn platform_id() -> Option<String> {
    use flyenv_platform::command::command_output;
    use std::{process::Command, time::Duration};

    let output = command_output(
        Command::new("/usr/sbin/ioreg").args(["-rd1", "-c", "IOPlatformExpertDevice"]),
        Duration::from_secs(3),
    )
    .ok()?;
    let text = std::str::from_utf8(&output.stdout).ok()?;
    output
        .status
        .success()
        .then(|| uuid_property(text))
        .flatten()
        .map(str::to_owned)
}

#[cfg(any(test, target_os = "macos"))]
fn uuid_property(text: &str) -> Option<&str> {
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("\"IOPlatformUUID\" = \""))?
        .strip_suffix('"')?;
    valid_guid(value).then_some(value)
}

#[cfg(any(test, target_os = "macos", target_os = "windows"))]
fn valid_guid(guid: &str) -> bool {
    guid.len() == 36
        && guid.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

#[cfg(target_os = "linux")]
fn platform_id() -> Option<String> {
    use std::{
        fs::File,
        io::{BufRead, BufReader, Read},
    };
    // The original prefers the DBus copy and takes the first line.
    for path in ["/var/lib/dbus/machine-id", "/etc/machine-id"] {
        let Ok(file) = File::open(path) else { continue };
        let mut first = String::new();
        if BufReader::new(file.take(1024))
            .read_line(&mut first)
            .is_ok()
            && !first.trim().is_empty()
        {
            return Some(first);
        }
    }
    let output = flyenv_platform::command::command_output(
        &mut std::process::Command::new("/bin/hostname"),
        std::time::Duration::from_secs(3),
    )
    .ok()?;
    output.status.success().then_some(())?;
    String::from_utf8(output.stdout).ok()
}

#[cfg(target_os = "windows")]
fn platform_id() -> Option<String> {
    use winreg::{
        RegKey,
        enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY},
    };

    let registry = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = registry
        .open_subkey_with_flags(
            r"SOFTWARE\Microsoft\Cryptography",
            KEY_READ | KEY_WOW64_64KEY,
        )
        .ok()?;
    let guid: String = key.get_value("MachineGuid").ok()?;
    valid_guid(&guid).then_some(guid)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn platform_id() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_the_identifier_property_in_legacy_ioreg_output() {
        let sample = "    \"UUID\" = \"ignore\"\n    \"IOPlatformUUID\" = \"B3B58E17-6783-7687-9AB3-DEFDE7865E08\"\n";
        assert_eq!(
            uuid_property(sample),
            Some("B3B58E17-6783-7687-9AB3-DEFDE7865E08")
        );
        assert_eq!(uuid_property("    \"IOPlatformUUID\" = \"broken\""), None);
    }
}
