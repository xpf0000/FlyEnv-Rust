use super::*;
use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_shared::preferences;
use std::{collections::BTreeMap, fs, time::Duration};
type Tags = BTreeMap<String, Vec<String>>;
#[derive(Serialize)]
pub(super) struct Catalog {
    zone: String,
    json: String,
}
const FILE: &str = "podman-image-tags.json";
fn parse(bytes: &[u8]) -> Result<Tags> {
    serde_json::from_slice(bytes).map_err(|e| Error::new("tags", e))
}
impl Podman {
    pub(super) fn catalog(&self) -> Result<Catalog> {
        let p = self.profile(false)?;
        let zone = fs::read_link("/etc/localtime")
            .ok()
            .and_then(|v| {
                v.to_str()?
                    .split_once("zoneinfo/")
                    .map(|(_, z)| z.to_string())
            })
            .unwrap_or_else(|| "UTC".into());
        let tags = if p.fixture {
            let path = p.home.join("tags.json");
            if path.is_symlink() {
                return Err(invalid());
            }
            if path.try_exists()? {
                parse(&fs::read(path)?)?
            } else {
                Tags::default()
            }
        } else {
            let path = self.root.join(FILE);
            let cached = fs::read(&path).ok().and_then(|b| parse(&b).ok());
            let fresh = path
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|t| t < Duration::from_secs(3 * 86400));
            if fresh && let Some(tags) = cached {
                tags
            } else {
                let next = request_io(async {
                    let response = client()?
                        .get("https://flyenv.com/static/podman/allImagesTags.json")
                        .timeout(Duration::from_secs(30))
                        .send()
                        .await
                        .and_then(|r| r.error_for_status())
                        .map_err(network)?;
                    parse(
                        &read_bounded(
                            response,
                            8 * 1024 * 1024,
                            Error::new("tags", "Catalog too large"),
                        )
                        .await?,
                    )
                });
                match next {
                    Ok(tags) => preferences::write(&self.root, FILE, tags)
                        .map_err(|e| Error::new("storage", e))?,
                    Err(e) => cached.ok_or(e)?,
                }
            }
        };
        Ok(Catalog {
            zone,
            json: serde_json::to_string(&tags).map_err(|e| Error::new("tags", e))?,
        })
    }
}
