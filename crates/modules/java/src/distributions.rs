//! FlyEnv's static Java package is identified by both distribution and version.
#[cfg(target_os = "macos")]
mod vendors;
use super::JavaModule;
use flyenv_core::download::{Progress, github_release, managed_zip::Publisher};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result, archive::Format};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Jdk;

const EXPANDED_JDK_BYTES: u64 = 1024 * 1024 * 1024;

fn parts(key: &str) -> Option<(&str, &str)> {
    let (vendor, version) = key.rsplit_once('-')?;
    if vendor.len() > 64
        || !vendor.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !vendor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        || version_components(version).is_none()
    {
        return None;
    }
    Some((vendor, version))
}

fn identify(version: &str, vendor: Option<&str>, url: &str) -> Option<String> {
    let key = format!("{}-{version}", vendor.unwrap_or("Java"));
    Jdk::accepts_url(&key, url).then_some(key)
}

impl Publisher for Jdk {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "static";
    const EXECUTABLE: &'static str = if cfg!(target_os = "macos") {
        "Contents/Home/bin/java"
    } else {
        "bin/java"
    };
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const EXPANDED_LIMIT: Option<u64> = Some(EXPANDED_JDK_BYTES);

    fn valid(key: &str) -> bool {
        parts(key).is_some()
    }

    fn url(key: &str) -> String {
        let Some((_, version)) = parts(key) else {
            return String::new();
        };
        let os = if cfg!(target_os = "macos") {
            "macos"
        } else {
            "linux"
        };
        let arch = if cfg!(target_arch = "aarch64") {
            "aarch64"
        } else {
            "x64"
        };
        format!("https://aka.ms/download-jdk/microsoft-jdk-{version}-{os}-{arch}.tar.gz")
    }

    fn accepts_url(key: &str, url: &str) -> bool {
        #[cfg(target_os = "macos")]
        if let Some((vendor, version)) = parts(key) {
            if vendor.eq_ignore_ascii_case("Temurin") {
                return vendors::temurin(version, url);
            } else if vendor.eq_ignore_ascii_case("Zulu") {
                return vendors::zulu(version, url).is_some();
            }
        }
        !url.is_empty() && url == Self::url(key)
    }

    fn sources(cache: &Path) -> Result<Vec<(String, String)>> {
        github_release::sourced_catalog(cache, "java", identify, None)
    }

    #[cfg(target_os = "macos")]
    fn extract_source(
        ctx: &flyenv_core::download::InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        key: &str,
        url: &str,
    ) -> Result<tempfile::TempDir> {
        if let Some((vendor, version)) = parts(key)
            && vendor.eq_ignore_ascii_case("Zulu")
        {
            let dir = vendors::zulu(version, url)
                .ok_or_else(|| Error::new("source", "Invalid Zulu JDK"))?;
            return vendors::unpack(archive, staging, EXPANDED_JDK_BYTES, version, dir, || {
                ctx.ensure_active()
            });
        }
        Self::extract(ctx, archive, staging, key)
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(Self::sources(cache)?
            .into_iter()
            .map(|(key, _)| key)
            .collect())
    }

    fn root(tree: &Path, _: &str) -> PathBuf {
        // The archive root contains the vendor's build number. Never select a
        // competing tree by filesystem iteration order.
        let mut homes = tree.read_dir().into_iter().flatten().filter_map(|item| {
            let path = item.ok()?.path();
            path.join(Self::EXECUTABLE).is_file().then_some(path)
        });
        match (homes.next(), homes.next()) {
            (Some(home), None) => home,
            _ => tree.to_owned(),
        }
    }
}

impl VersionProvider for JavaModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(self.projects.owner())
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages
            .removal_identity(self.projects.owner(), version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(self.projects.owner(), version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the selected Java installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let Some(token) = identity.filter(|v| !v.is_empty() && Jdk::valid(version)) else {
            return self.uninstall(version).map(|_| None);
        };
        let bin = self
            .projects
            .root()
            .join(Jdk::DIRECTORY)
            .join(Jdk::dirname(version))
            .join(Jdk::EXECUTABLE);
        self.projects.with_runtime_idle(&bin, || {
            self.packages.remove(
                self.projects.owner(),
                &self.operation,
                version,
                Some(token),
                |_, _| Ok(()),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn different_vendors_cannot_substitute_builds_architectures_or_origins() {
        let arch = if cfg!(target_arch = "aarch64") {
            "aarch64"
        } else {
            "x64"
        };
        let a = format!(
            "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.8%2B9/OpenJDK21U-jdk_{arch}_mac_hotspot_21.0.8_9.tar.gz"
        );
        let b =
            format!("https://cdn.azul.com/zulu/bin/zulu21.44.17-ca-jdk21.0.8-macosx_{arch}.tar.gz");
        for (vendor, url, other) in [("Temurin", &a, &b), ("Zulu", &b, &a)] {
            let accepts = |url: &str| identify("21.0.8", Some(vendor), url).is_some();
            assert!(accepts(url));
            for wrong in [
                other.clone(),
                url.replace(arch, "sparc"),
                url.replace("21.0.8", "21.0.7"),
                url.replace("https://", "https://other.example/"),
                format!("{url}?override"),
                url.replace("/bin/", "/bin/../").replace("%2B9", "%2B10"),
            ] {
                assert!(!accepts(&wrong));
            }
        }
    }

    #[test]
    fn release_identity_includes_vendor_and_validates_the_original_endpoint() {
        let url = Jdk::url("openjdk-21.0.7.1");
        assert_eq!(
            identify("21.0.7.1", Some("openjdk"), &url).as_deref(),
            Some("openjdk-21.0.7.1")
        );
        assert_eq!(
            identify("21.0.7.1", None, &url).as_deref(),
            Some("Java-21.0.7.1")
        );
        assert!(identify("21.0.7.1", Some("../jdk"), &url).is_none());
        assert!(identify("21.0.7.2", Some("openjdk"), &url).is_none());
        assert!(identify("21.0.7.1", None, &url.replace("aka.ms", "example.invalid")).is_none());
        assert_ne!(Jdk::dirname("Temurin-21.0.8"), Jdk::dirname("Zulu-21.0.8"));
    }
}
