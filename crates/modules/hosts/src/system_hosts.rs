//! Read-only OS boundary. The renderer cannot choose the input file or supply hostnames.
use crate::Sites;
use flyenv_shared::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, path::Path};
#[cfg(unix)]
use std::{fs, io::Read};

pub(super) const LIMIT: usize = 1024 * 1024;
const BEGIN: &str = "#X-HOSTS-BEGIN#";
const END: &str = "#X-HOSTS-END#";

#[derive(Serialize)]
pub(super) struct Preview {
    path: String,
    content: String,
    digest: String,
    entries: Option<String>,
    merged: Option<String>,
    error: Option<String>,
}

pub(super) fn entries(rows: &[Value]) -> Result<String> {
    entries_for_families(rows, true)
}

pub(super) fn entries_for_families(rows: &[Value], ipv6: bool) -> Result<String> {
    let mut seen = HashSet::new();
    let mut result = String::new();
    for row in rows.iter().filter(|row| row["legacyReview"] != true) {
        let name = row["name"].as_str().unwrap_or_default();
        let alias = row["alias"].as_str().unwrap_or_default();
        let mut names: Vec<_> = std::iter::once(name)
            .chain(alias.split(|c: char| c.is_whitespace() || c == ',' || c == ';'))
            .filter(|n| !n.is_empty())
            .collect();
        names.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        for name in names {
            let folded = name.trim().to_ascii_lowercase();
            if matches!(folded.as_str(), "localhost" | "127.0.0.1" | "::1")
                || folded.ends_with(".localhost")
                || !seen.insert(name)
            {
                continue;
            }
            if name
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '#')
            {
                return Err(Error::new(
                    "hostsName",
                    "A registered hostname contains a hosts-file separator",
                ));
            }
            for ip in std::iter::once("127.0.0.1").chain(ipv6.then_some("::1")) {
                if !result.is_empty() {
                    result.push('\n');
                }
                result.push_str(ip);
                result.push_str("     ");
                result.push_str(name);
            }
            if result.len() > LIMIT {
                return Err(size_error());
            }
        }
    }
    Ok(result)
}

fn size_error() -> Error {
    Error::new("hostsSize", "The hosts file exceeds the 1 MiB limit")
}

pub(super) fn managed_block(entries: &str) -> String {
    format!("{BEGIN}\n{entries}\n{END}")
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub(super) fn matches_block(content: &str, receipt: &str) -> bool {
    let mut found = None;
    reconcile_with(content, "", |block| {
        found = Some(found.is_none() && format!("{:x}", Sha256::digest(block)) == receipt)
    })
    .is_ok()
        && found == Some(true)
}

// Only complete marker lines claim ownership. Comments and end-of-line examples
// must not let the preview remove unrelated records.
pub(super) fn reconcile(content: &str, entries: &str) -> Result<String> {
    reconcile_with(content, entries, |_| {})
}

fn reconcile_with(content: &str, entries: &str, mut visit: impl FnMut(&str)) -> Result<String> {
    let text = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut output = content[..content.len() - text.len()].to_owned();
    let mut block = (!entries.is_empty()).then(|| managed_block(entries));
    let markers = || {
        Error::new(
            "hostsMarkers",
            "Ambiguous FlyEnv hosts markers. Check the system file before applying changes.",
        )
    };
    let mut begin = None;
    let mut offset = 0;
    let mut copied = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let body = line.strip_suffix('\n').unwrap_or(line);
        match body.strip_suffix('\r').unwrap_or(body) {
            BEGIN if begin.is_none() => begin = Some(start),
            BEGIN => return Err(markers()),
            END => {
                let first = begin.take().ok_or_else(markers)?;
                visit(&text[first..start + END.len()]);
                output.push_str(&text[copied..first]);
                if let Some(replacement) = block.take() {
                    output.push_str(&replacement);
                    copied = start + END.len();
                } else {
                    copied = offset;
                }
            }
            _ => {}
        }
    }
    if begin.is_some() {
        return Err(markers());
    }
    output.push_str(&text[copied..]);
    if let Some(block) = block {
        if !text.is_empty() && !output.ends_with('\n') {
            output.push('\n');
        }
        output.push_str(&block);
        output.push('\n');
    }
    if output.len() > LIMIT {
        return Err(size_error());
    }
    Ok(output)
}

#[cfg(unix)]
pub(super) fn read(path: &Path) -> Result<String> {
    Ok(snapshot(path)?.content)
}

#[cfg(unix)]
pub(super) struct Snapshot {
    pub(super) content: String,
    pub(super) dev: u64,
    pub(super) ino: u64,
}

#[cfg(unix)]
pub(super) fn snapshot(path: &Path) -> Result<Snapshot> {
    use std::os::unix::fs::OpenOptionsExt;
    // Both production paths are absolute and under OS-owned directories.
    if path.canonicalize()? != path {
        return Err(Error::new(
            "hostsIdentity",
            "The system hosts path is redirected",
        ));
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let metadata = file.metadata()?;
    checked_snapshot(path, metadata, || {
        let mut bytes = Vec::new();
        file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

/// Only the authenticated, fixed host.readHosts operation can supply a
/// protected snapshot. It accepts no renderer path or file descriptor.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn signed_snapshot(pid: u32) -> Result<Snapshot> {
    let path = system_path();
    if path.canonicalize()? != path {
        return Err(Error::new(
            "hostsIdentity",
            "The system hosts path is redirected",
        ));
    }
    checked_snapshot(path, path.symlink_metadata()?, || {
        let (_, mut reply) = flyenv_platform::helper::Endpoint::system().call::<Value>(
            "host",
            "readHosts",
            &[],
            Some(pid),
        )?;
        let invalid = || Error::new("hostsIdentity", "Invalid system hosts snapshot");
        let Some(Value::String(content)) = reply.get_mut("content").map(Value::take) else {
            return Err(invalid());
        };
        if reply["digest"] != format!("{:x}", Sha256::digest(content.as_bytes())) {
            return Err(invalid());
        }
        Ok(content.into_bytes())
    })
}

#[cfg(unix)]
fn checked_snapshot(
    path: &Path,
    metadata: fs::Metadata,
    read: impl FnOnce() -> Result<Vec<u8>>,
) -> Result<Snapshot> {
    use std::os::unix::fs::MetadataExt;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(Error::new(
            "hostsIdentity",
            "Expected a regular, singly linked system hosts file",
        ));
    }
    if metadata.len() > LIMIT as u64 {
        return Err(size_error());
    }
    let bytes = read()?;
    if bytes.len() > LIMIT {
        return Err(size_error());
    }
    let current = path.symlink_metadata()?;
    if current.dev() != metadata.dev()
        || current.ino() != metadata.ino()
        || current.nlink() != 1
        || current.len() != bytes.len() as u64
        || (
            current.mtime(),
            current.mtime_nsec(),
            current.ctime(),
            current.ctime_nsec(),
        ) != (
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        )
    {
        return Err(Error::new(
            "hostsChanged",
            "The hosts file changed while reading. Refresh to retry.",
        ));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| Error::new("encoding", "Expected UTF-8 system hosts text"))?;
    if text.contains('\0') {
        return Err(Error::new(
            "encoding",
            "The hosts file contains binary data",
        ));
    }
    Ok(Snapshot {
        content: text,
        dev: metadata.dev(),
        ino: metadata.ino(),
    })
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn system_path() -> &'static Path {
    #[cfg(target_os = "macos")]
    let path = Path::new("/private/etc/hosts");
    #[cfg(target_os = "linux")]
    let path = Path::new("/etc/hosts");
    path
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn preview(sites: &Sites) -> Result<Preview> {
    // The original passive preview also initializes an absent site registry.
    let path = system_path();
    Ok(build_preview(path, read(path)?, sites.hosts_entries()))
}

pub(super) fn preview_from(sites: &Sites, path: &Path, content: String) -> Preview {
    build_preview(path, content, sites.preview_entries())
}

fn build_preview(path: &Path, content: String, entries: Result<String>) -> Preview {
    let mut result = Preview {
        path: path.display().to_string(),
        digest: format!("{:x}", Sha256::digest(content.as_bytes())),
        content,
        entries: None,
        merged: None,
        error: None,
    };
    match entries.and_then(|entries| {
        let pending = reconcile(&result.content, &entries);
        result.entries = Some(entries);
        pending
    }) {
        Ok(merged) => result.merged = Some(merged),
        Err(error) => result.error = Some(error.message),
    }
    result
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub(super) fn preview(_: &Sites) -> Result<Preview> {
    Err(Error::new(
        "unsupported_platform",
        "System hosts preview is available on macOS and Linux",
    ))
}

#[cfg(all(test, unix))]
mod tests;
