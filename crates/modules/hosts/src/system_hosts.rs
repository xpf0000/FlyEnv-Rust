//! Read-only OS boundary. The renderer cannot choose the input file or supply hostnames.
use crate::Sites;
use flyenv_shared::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, io::Read, path::Path};

const LIMIT: usize = 1024 * 1024;
const BEGIN: &str = "#X-HOSTS-BEGIN#";
const END: &str = "#X-HOSTS-END#";

#[derive(Serialize)]
pub(super) struct Preview {
    path: String,
    content: String,
    digest: String,
    entries: String,
    merged: Option<String>,
    error: Option<String>,
}

pub(super) fn entries(rows: &[Value]) -> Result<String> {
    let mut seen = HashSet::new();
    let mut result = String::new();
    for row in rows {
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
            for ip in ["127.0.0.1", "::1"] {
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

// Match the Unix Helper's mergeManagedHosts, including its ownership of a removed
// block's line ending. All slices outside the original markers stay byte-exact.
fn reconcile(mut rest: &str, entries: &str) -> Result<String> {
    let mut output = String::new();
    let mut block = (!entries.is_empty()).then(|| format!("{BEGIN}\n{entries}\n{END}"));
    let mut encountered = false;
    loop {
        match (rest.find(BEGIN), rest.find(END)) {
            (None, None) => break,
            (Some(start), Some(end))
                if end >= start + BEGIN.len()
                    && !rest[start + BEGIN.len()..end].contains(BEGIN) =>
            {
                encountered = true;
                output.push_str(&rest[..start]);
                rest = &rest[end + END.len()..];
                if let Some(replacement) = block.take() {
                    output.push_str(&replacement);
                } else if output.is_empty() || output.ends_with('\n') {
                    rest = rest
                        .strip_prefix("\r\n")
                        .or_else(|| rest.strip_prefix('\n'))
                        .unwrap_or(rest);
                }
            }
            _ => {
                return Err(Error::new(
                    "hostsMarkers",
                    "Ambiguous FlyEnv hosts markers. Check the system file before applying changes.",
                ));
            }
        }
    }
    output.push_str(rest);
    if !encountered && let Some(block) = block {
        if !output.is_empty() && !output.ends_with('\n') {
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
fn read(path: &Path) -> Result<String> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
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
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(Error::new(
            "hostsIdentity",
            "Expected a regular, singly linked system hosts file",
        ));
    }
    if metadata.len() > LIMIT as u64 {
        return Err(size_error());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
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
    Ok(text)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn preview(sites: &Sites) -> Result<Preview> {
    #[cfg(target_os = "macos")]
    let path = Path::new("/private/etc/hosts");
    #[cfg(target_os = "linux")]
    let path = Path::new("/etc/hosts");
    let content = read(path)?;
    let mut result = Preview {
        path: path.display().to_string(),
        digest: format!("{:x}", Sha256::digest(content.as_bytes())),
        content,
        entries: String::new(),
        merged: None,
        error: None,
    };
    match sites.hosts_entries().and_then(|entries| {
        result.entries = entries;
        reconcile(&result.content, &result.entries)
    }) {
        Ok(merged) => result.merged = Some(merged),
        Err(error) => result.error = Some(error.message),
    }
    Ok(result)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) fn preview(_: &Sites) -> Result<Preview> {
    Err(Error::new(
        "unsupported_platform",
        "System hosts preview is available on macOS and Linux",
    ))
}

#[cfg(all(test, unix))]
mod tests;
