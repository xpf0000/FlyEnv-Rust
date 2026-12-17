// A stable release may publish only a checked pointer to the exact nightly
// that upstream promoted. Keep one installation identity for that build.
use super::{
    Asset, Client, FEED, Release, SITE, Variant, api, network, parse_sha256, read_bounded, valid,
    variant,
};
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::time::Duration;

const POINTER: &str = "nightly-tag.txt";
const LIMIT: usize = 32;

fn invalid() -> Error {
    Error::new("catalog", "Invalid official llama.cpp stable build pointer")
}

fn pointer_digest(tag: &str, asset: &Asset) -> Result<String> {
    if !valid(tag)
        || asset.name != POINTER
        || asset.browser_download_url != format!("{SITE}/{tag}/{POINTER}")
        || !(1..=LIMIT as u64).contains(&asset.size)
    {
        return Err(invalid());
    }
    parse_sha256(asset.digest.as_deref().ok_or_else(invalid)?)
}

fn build_tag(bytes: &[u8], size: u64, digest: &str) -> Result<String> {
    if bytes.len() as u64 != size || format!("{:x}", Sha256::digest(bytes)) != digest {
        return Err(invalid());
    }
    let tag = std::str::from_utf8(bytes).map_err(|_| invalid())?.trim();
    if tag.strip_prefix('b').is_none_or(|number| {
        !(1..=12).contains(&number.len()) || !number.bytes().all(|byte| byte.is_ascii_digit())
    }) {
        return Err(invalid());
    }
    Ok(tag.into())
}

fn promoted(stable: String, expected: &str, release: Release) -> Result<Option<Variant>> {
    if release.tag_name != expected || !release.prerelease || release.draft {
        return Err(invalid());
    }
    let mut row = release
        .assets
        .iter()
        .find_map(|asset| variant(expected, asset));
    if let Some(row) = &mut row {
        if row.sha256.is_none() {
            return Err(invalid());
        }
        row.promoted_as = Some(stable);
    }
    Ok(row)
}

pub(super) async fn resolve(client: &Client, release: Release) -> Result<Option<Variant>> {
    let Some(pointer) = release.assets.iter().find(|asset| asset.name == POINTER) else {
        return Ok(None);
    };
    let digest = pointer_digest(&release.tag_name, pointer)?;
    let response = super::super::archive::client()?
        .get(&pointer.browser_download_url)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    let bytes = read_bounded(response, LIMIT, invalid()).await?;
    let expected = build_tag(&bytes, pointer.size, &digest)?;
    let build = api(client, format!("{FEED}/tags/{expected}")).await?;
    promoted(release.tag_name, &expected, build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticated_pointer_is_not_a_path_or_arbitrary_tag() {
        for (bytes, valid) in [
            (b"b13368\n".as_slice(), true),
            (b"../build\n".as_slice(), false),
            (b"b13368\nb13369\n".as_slice(), false),
            (b"v1.2.0\n".as_slice(), false),
        ] {
            let digest = format!("{:x}", Sha256::digest(bytes));
            assert_eq!(build_tag(bytes, bytes.len() as u64, &digest).is_ok(), valid);
            assert!(build_tag(bytes, bytes.len() as u64 + 1, &digest).is_err());
            assert!(build_tag(bytes, bytes.len() as u64, "").is_err());
        }
    }

    #[test]
    fn promotion_keeps_the_underlying_build_and_requires_its_publisher_digest() -> Result<()> {
        let release = |tag: &str, digest: Option<String>| Release {
            tag_name: tag.into(),
            prerelease: true,
            draft: false,
            assets: vec![Asset {
                name: format!("llama-{tag}-bin-macos-arm64.tar.gz"),
                browser_download_url: format!("{SITE}/{tag}/llama-{tag}-bin-macos-arm64.tar.gz"),
                size: 1700,
                digest,
            }],
        };
        let sha = Some(format!("sha256:{}", "a".repeat(64)));
        let row = promoted("v1.2.0".into(), "b13368", release("b13368", sha.clone()))?
            .expect("supported arm64 asset");
        assert_eq!(row.release, "b13368");
        assert_eq!(row.promoted_as.as_deref(), Some("v1.2.0"));
        assert!(promoted("v1.2.0".into(), "b13368", release("b13369", sha)).is_err());
        assert!(promoted("v1.2.0".into(), "b13368", release("b13368", None)).is_err());
        Ok(())
    }
}
