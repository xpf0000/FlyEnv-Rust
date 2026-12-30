use super::{InstallContext, TransferState};
use flyenv_shared::{Error, Result};
use reqwest::{Client, Response};
use sha2::{Digest, Sha256};
use std::{
    future::{Future, ready},
    io,
    path::Path,
    time::{Duration, Instant},
};
use tokio::io::AsyncWriteExt;

pub fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Into::into)
}
/// Drop the owned HTTP request and its private client when application admission is revoked.
pub fn request_io<T>(operation: impl std::future::Future<Output = Result<T>>) -> Result<T> {
    let runtime = runtime()?;
    if flyenv_platform::command::Cancellation::current().is_none() {
        return runtime.block_on(operation);
    }
    runtime.block_on(async {
        let cancelled = async {
            loop {
                flyenv_platform::command::check_active()?;
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        tokio::select! { result = operation => result, result = cancelled => result }
    })
}
pub fn network(error: reqwest::Error) -> Error {
    Error::new("network", error)
}
pub fn client() -> Result<Client> {
    super::client_builder()
        .https_only(true)
        .user_agent("FlyEnv-Native-PoC")
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(network)
}
pub fn parse_sha256(value: &str) -> Result<String> {
    let digest = value
        .strip_prefix("sha256:")
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| Error::new("checksum", "Unsupported or malformed publisher digest"))?;
    Ok(digest.to_ascii_lowercase())
}

pub async fn read_bounded(
    mut response: Response,
    limit: usize,
    overflow: Error,
) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        if chunk.len() > limit - bytes.len() {
            return Err(overflow);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// The module supplies the response from its authorized origin and all applicable digests.
pub async fn write_verified(
    response: Response,
    dest: &Path,
    max_bytes: u64,
    expected: &[&str],
    ctx: &InstallContext,
) -> Result<String> {
    write_archive_to(
        response,
        tokio::fs::File::create_new(dest),
        max_bytes,
        expected,
        ctx,
    )
    .await
}

/// Write a verified transfer into an already opened exclusive staging file.
/// The provider owns the file's directory and commits it after validation.
pub async fn write_verified_file(
    response: Response,
    output: std::fs::File,
    max_bytes: u64,
    expected: &[&str],
    ctx: &InstallContext,
) -> Result<String> {
    write_archive_to(
        response,
        ready(Ok(tokio::fs::File::from_std(output))),
        max_bytes,
        expected,
        ctx,
    )
    .await
}

pub async fn write_download(response: Response, dest: &Path, ctx: &InstallContext) -> Result<()> {
    write_archive(response, dest, ctx).await
}

pub(super) async fn write_archive(
    response: Response,
    dest: &Path,
    ctx: &InstallContext,
) -> Result<()> {
    let mut response = response.error_for_status().map_err(network)?;
    let total = response.content_length();
    let mut bytes = 0u64;
    let mut output = tokio::fs::File::create_new(dest).await?;
    let mut speed = 0.0;
    let mut sample = Instant::now();
    let mut last_bytes = 0;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        bytes += chunk.len() as u64;
        output.write_all(&chunk).await?;
        let elapsed = sample.elapsed().as_secs_f64();
        if elapsed >= 0.2 || last_bytes == 0 {
            speed = (bytes - last_bytes) as f64 / elapsed.max(0.001);
            sample = Instant::now();
            last_bytes = bytes;
        }
        ctx.update(|progress| {
            progress.bytes = bytes;
            progress.total = total;
            progress.speed = speed;
            progress.percent = total
                .filter(|n| *n > 0)
                .map(|n| 100.0 * bytes as f64 / n as f64);
        })?;
    }
    output.sync_all().await?;
    ctx.update(|progress| progress.state = TransferState::Installing)?;
    Ok(())
}

async fn write_archive_to(
    response: Response,
    file: impl Future<Output = io::Result<tokio::fs::File>>,
    max_bytes: u64,
    expected: &[&str],
    ctx: &InstallContext,
) -> Result<String> {
    let mut response = response.error_for_status().map_err(network)?;
    let total = response.content_length();
    let too_large = || Error::new("size", "Package exceeds download limit");
    if total.is_some_and(|n| n > max_bytes) {
        return Err(too_large());
    }
    let mut bytes = 0u64;
    let mut output = file.await?;
    let mut digest = Sha256::new();
    let mut speed = 0.0;
    let mut sample = Instant::now();
    let mut last_bytes = 0;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        bytes = bytes
            .checked_add(chunk.len() as u64)
            .ok_or_else(too_large)?;
        if bytes > max_bytes {
            return Err(too_large());
        }
        output.write_all(&chunk).await?;
        digest.update(&chunk);
        let elapsed = sample.elapsed().as_secs_f64();
        if elapsed >= 0.2 || last_bytes == 0 {
            speed = (bytes - last_bytes) as f64 / elapsed.max(0.001);
            sample = Instant::now();
            last_bytes = bytes;
        }
        ctx.update(|progress| {
            progress.bytes = bytes;
            progress.total = total;
            progress.speed = speed;
            progress.percent = total
                .filter(|n| *n > 0)
                .map(|n| 100.0 * bytes as f64 / n as f64);
        })?;
    }
    output.sync_all().await?;
    if bytes == 0 || total.is_some_and(|n| n != bytes) {
        return Err(Error::new("length", "Incomplete response"));
    }
    ctx.update(|progress| progress.state = TransferState::Verifying)?;
    let actual = format!("{:x}", digest.finalize());
    if expected
        .iter()
        .any(|hash| !actual.eq_ignore_ascii_case(hash))
    {
        return Err(Error::new(
            "checksum",
            "SHA-256 differs from publisher metadata",
        ));
    }
    ctx.update(|progress| progress.sha256 = Some(actual.clone()))?;
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publisher_digest_requires_sha256_with_exact_hex_length() {
        let hex = "ABCDEF01".repeat(8);
        assert_eq!(
            parse_sha256(&format!("sha256:{hex}")).unwrap(),
            hex.to_ascii_lowercase()
        );
        for invalid in [
            format!("sha512:{hex}"),
            format!("sha256:{hex}0"),
            "sha256:bad".into(),
        ] {
            assert_eq!(parse_sha256(&invalid).unwrap_err().code, "checksum");
        }
    }
}
