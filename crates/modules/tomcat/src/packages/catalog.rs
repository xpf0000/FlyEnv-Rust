//! Preserve the macOS feed request and cache while validating each Tomcat row independently.
use super::ApacheTomcat;
use flyenv_core::download::{
    client,
    github_release::{self, CACHE},
    managed_zip::Publisher,
    network, read_bounded, request_io,
};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result};
use std::{path::Path, time::Duration};

pub(super) fn load(root: &Path) -> Result<Vec<String>> {
    if let Some(list) = github_release::cached_versions(root) {
        return Ok(list);
    }
    let arch = if cfg!(target_arch = "aarch64") {
        "arm"
    } else {
        "x86"
    };
    let body = serde_json::json!({"app":ApacheTomcat::BIN,"os":"mac","arch":arch});
    let request = client()?
        .post("https://api.one-env.com/api/version/fetch")
        .header("Content-Type", "application/json")
        .body(body.to_string());
    let bytes = request_io(async {
        let response = request
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        read_bounded(
            response,
            1024 * 1024,
            Error::new("size", "Release metadata too large"),
        )
        .await
    })?;
    let list = parse(&bytes)?;
    if !list.is_empty()
        && !root.join(CACHE).is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &list)
    {
        eprintln!("Could not cache Tomcat releases: {e}");
    }
    Ok(list)
}

fn parse(bytes: &[u8]) -> Result<Vec<String>> {
    #[derive(serde::Deserialize)]
    struct Feed {
        code: u32,
        data: Vec<serde_json::Value>,
    }
    let feed: Feed = serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
    if feed.code != 200 {
        return Err(Error::new("catalog", "Tomcat catalog unavailable"));
    }
    let mut versions: Vec<_> = feed
        .data
        .iter()
        .filter_map(|row| {
            let version = row.get("version")?.as_str()?;
            if !github_release::valid(version) {
                return None;
            }
            (row.get("url")?.as_str()? == ApacheTomcat::url(version)).then(|| version.to_owned())
        })
        .collect();
    versions.sort_by_cached_key(|v| (std::cmp::Reverse(version_components(v)), v.clone()));
    versions.dedup();
    Ok(versions)
}

#[cfg(test)]
#[test]
fn catalog_skips_only_untrusted_rows() {
    let feed = br#"{"code":200,"data":[
        {"version":"9.0.120","url":"https://dlcdn.apache.org/tomcat/tomcat-9/v9.0.120/bin/apache-tomcat-9.0.120.tar.gz"},
        {"version":"9.00.120","url":"https://dlcdn.apache.org/tomcat/tomcat-9/v9.00.120/bin/apache-tomcat-9.00.120.tar.gz"},
        {"version":"11.0.30","url":"https://invalid.test/archive"},
        {"version":"10.1.63-RC","url":"https://dlcdn.apache.org/tomcat/tomcat-10/v10.1.63-RC/bin/apache-tomcat-10.1.63-RC.tar.gz"},
        {"version":"11.0.30"},null,
        {"version":"10.1.63","url":"https://dlcdn.apache.org/tomcat/tomcat-10/v10.1.63/bin/apache-tomcat-10.1.63.tar.gz"},
        {"version":"9.0.120","url":"https://dlcdn.apache.org/tomcat/tomcat-9/v9.0.120/bin/apache-tomcat-9.0.120.tar.gz"}
    ]}"#;
    assert_eq!(parse(feed).unwrap(), ["10.1.63", "9.0.120", "9.00.120"]);
}
