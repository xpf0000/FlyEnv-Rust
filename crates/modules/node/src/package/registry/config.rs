//! Read npm's registry-specific keys. Configured scopes survive later changes
//! of the default registry. A malformed private registry must never cause its
//! package names to be looked up in the public registry instead.
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use reqwest::{Url, header::HeaderValue};
use std::{
    collections::HashMap,
    env,
    fs::File,
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const DEFAULT: &str = "https://registry.npmjs.org/";
const LIMIT: u64 = 1024 * 1024;

#[derive(Default)]
pub(super) struct Config {
    registries: HashMap<String, Url>,
    auth: HashMap<Url, Credentials>,
}

fn invalid() -> Error {
    Error::new("npmrc", "Check the registry settings in .npmrc")
}

pub(super) fn loopback(url: &Url) -> bool {
    matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
}

fn base(value: &str) -> Result<Url> {
    if value.len() > 4096
        || value.contains(['%', '\\', '$'])
        || value.chars().any(char::is_whitespace)
    {
        return Err(invalid());
    }
    let mut url = Url::parse(value).map_err(|_| invalid())?;
    if !(url.scheme() == "https" || url.scheme() == "http" && loopback(&url))
        || url.username() != ""
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.host_str().is_none()
    {
        return Err(invalid());
    }
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()))
    }
    Ok(url)
}

fn read(path: &Path, root: &Path) -> Result<String> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e.into()),
        Ok(_) => {}
    }
    let checked = files::checked_private_file(path, root)?;
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&checked)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > LIMIT {
        return Err(invalid());
    }
    let mut text = String::new();
    file.take(LIMIT + 1).read_to_string(&mut text)?;
    let entry = files::checked_private_file(path, root)?.symlink_metadata()?;
    if text.len() as u64 > LIMIT
        || files::file_id(&entry)? != files::file_id(&meta)?
        || entry.len() != meta.len()
        || entry.modified()? != meta.modified()?
    {
        return Err(invalid());
    }
    Ok(text)
}

fn setting(key: &str) -> Option<String> {
    env::var(format!("npm_config_{key}"))
        .ok()
        .or_else(|| env::var(format!("NPM_CONFIG_{}", key.to_ascii_uppercase())).ok())
        .filter(|s| !s.is_empty())
}

fn value(s: &str) -> Result<&str> {
    let s = s.trim();
    if let Some(first @ ('"' | '\'')) = s.chars().next() {
        let (quoted, rest) = s[1..].split_once(first).ok_or_else(invalid)?;
        let tail = rest.trim();
        if !tail.is_empty() && !tail.starts_with([';', '#']) {
            return Err(invalid());
        }
        return Ok(quoted);
    }
    Ok(s.split([';', '#']).next().unwrap_or_default().trim())
}

#[derive(Clone, Copy)]
enum Source {
    User,
    RegistryOnly,
}

impl Config {
    #[cfg(test)]
    pub(super) fn isolated(text: &str) -> Result<Self> {
        let mut config = Self::default();
        config.merge(text, Source::RegistryOnly)?;
        Ok(config)
    }

    pub(super) fn load(project: &Path, cwd: Option<&Path>, home: Option<&Path>) -> Result<Self> {
        let mut config = Self::default();
        if let Some(home) = home {
            config.registries.insert("registry".into(), base(DEFAULT)?);
            if let Some(prefix) = env::var_os("PREFIX")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
            {
                config.merge(
                    &read(&prefix.join("etc/npmrc"), &prefix)?,
                    Source::RegistryOnly,
                )?;
            }
            let user = setting("userconfig").map_or_else(|| home.join(".npmrc"), PathBuf::from);
            if !user.starts_with(home) {
                return Err(invalid());
            }
            config.merge(&read(&user, home)?, Source::User)?;
        }
        if let Some(url) = setting("registry") {
            let url = base(&url)?;
            if home.is_some() || loopback(&url) {
                config.registries.insert("registry".into(), url);
            }
        }
        for directory in [Some(project), cwd].into_iter().flatten() {
            if !directory.is_absolute()
                || !directory.is_dir()
                || directory.canonicalize()? != directory
            {
                return Err(Error::new(
                    "npmrc",
                    "Project or Node directory is unavailable",
                ));
            }
            config.merge(
                &read(&directory.join(".npmrc"), directory)?,
                Source::RegistryOnly,
            )?;
        }
        Ok(config)
    }

    fn merge(&mut self, text: &str, source: Source) -> Result<()> {
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with([';', '#']) {
                continue;
            }
            let (key, raw) = line.split_once('=').unwrap_or((line, ""));
            let key = key.trim().trim_matches(['"', '\'']);
            if key == "registry" || key.starts_with('@') && key.ends_with(":registry") {
                self.registries.insert(key.to_owned(), base(value(raw)?)?);
            } else if key.to_ascii_lowercase().starts_with("registry")
                || key.starts_with('@') && key.to_ascii_lowercase().contains("registry")
            {
                return Err(invalid());
            } else if matches!(source, Source::User) && key.starts_with("//") {
                self.credential(key, raw)?;
            }
        }
        Ok(())
    }

    fn credential(&mut self, key: &str, raw: &str) -> Result<()> {
        let Some((path, field)) = key.rsplit_once(':') else {
            return Ok(());
        };
        if !matches!(field, "_authToken" | "_auth" | "username" | "_password") {
            return Ok(());
        }
        let credentials = self
            .auth
            .entry(base(&format!("https:{path}"))?)
            .or_default();
        let slot = match field {
            "_authToken" => &mut credentials.token,
            "_auth" => &mut credentials.basic,
            "username" => &mut credentials.user,
            _ => &mut credentials.password,
        };
        *slot = Some(value(raw)?.to_owned());
        Ok(())
    }

    pub(super) fn endpoint(&self, name: &str) -> Result<(Url, Option<HeaderValue>)> {
        // Names are already validated by ranges::target. npm encodes the
        // complete scoped name as a single path component.
        let registry = name
            .split_once('/')
            .and_then(|(scope, _)| self.registries.get(&format!("{scope}:registry")))
            .or_else(|| self.registries.get("registry"))
            .ok_or_else(|| {
                Error::new(
                    "npmrc",
                    "Set an explicit registry in the project's .npmrc for this isolated profile",
                )
            })?;
        let path = name.replace('@', "%40").replace('/', "%2F");
        let url = registry.join(&path).map_err(|_| invalid())?;
        if !url.as_str().starts_with(registry.as_str()) {
            return Err(invalid());
        }
        let auth = self
            .auth
            .iter()
            .filter(|(origin, _)| registry.as_str().starts_with(origin.as_str()))
            .max_by_key(|(origin, _)| origin.as_str().len())
            .map(|(_, auth)| auth.header())
            .transpose()?;
        Ok((url, auth))
    }
}

// Only a trusted user's explicitly scoped HTTPS credential may expand an
// environment variable. A project's .npmrc cannot name a variable to disclose.
#[derive(Default)]
struct Credentials {
    token: Option<String>,
    basic: Option<String>,
    user: Option<String>,
    password: Option<String>,
}

impl Credentials {
    fn header(&self) -> Result<HeaderValue> {
        fn resolve(value: &str) -> Result<String> {
            let s = match value.strip_prefix("${").and_then(|s| s.strip_suffix('}')) {
                Some(name) => env::var(name).map_err(|_| invalid())?,
                None => value.to_owned(),
            };
            if s.is_empty() || s.contains("${") {
                return Err(invalid());
            }
            Ok(s)
        }
        let header = if let Some(token) = &self.token {
            format!("Bearer {}", resolve(token)?)
        } else if let Some(basic) = &self.basic {
            format!("Basic {}", resolve(basic)?)
        } else if let (Some(user), Some(password)) = (&self.user, &self.password) {
            let mut bytes = format!("{}:", resolve(user)?).into_bytes();
            STANDARD
                .decode_vec(resolve(password)?, &mut bytes)
                .map_err(|_| invalid())?;
            format!("Basic {}", STANDARD.encode(bytes))
        } else {
            return Err(invalid());
        };
        let mut header = HeaderValue::from_str(&header).map_err(|_| invalid())?;
        header.set_sensitive(true);
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn scopes_survive_later_defaults_and_cannot_redirect_credentials() {
        let mut config = Config::default();
        config.merge("registry=https://example.test/packages/\n//example.test/packages/:_authToken=fixture\n//example.test/packages/team/:_authToken=team", Source::User).unwrap();
        config.merge("@org:registry = \"https://example.test/packages/team\" # comment\n//example.test/packages/team/:_authToken=ignored",Source::RegistryOnly).unwrap();
        let (url, header) = config.endpoint("@org/data").unwrap();
        assert_eq!(
            url.as_str(),
            "https://example.test/packages/team/%40org%2Fdata"
        );
        assert_eq!(header.as_ref().unwrap(), "Bearer team");
        assert!(header.unwrap().is_sensitive());
        assert_eq!(config.endpoint("pkg").unwrap().1.unwrap(), "Bearer fixture");

        for addr in [
            "https://example.test/packages-2/",
            "https://example.test:444/packages/",
            "https://example.test.other/packages/",
            "http://127.0.0.1:8000/packages/",
        ] {
            config
                .merge(&format!("registry={addr}"), Source::RegistryOnly)
                .unwrap();
            assert!(config.endpoint("pkg").unwrap().1.is_none());
            assert_eq!(
                config.endpoint("@org/data").unwrap().1.unwrap(),
                "Bearer team"
            );
        }
        config.merge("//example.test/another/:username=example\n//example.test/another/:_password=ZmFrZQ==\nregistry=https://example.test/another",Source::User).unwrap();
        assert_eq!(
            config.endpoint("pkg").unwrap().1.unwrap(),
            "Basic ZXhhbXBsZTpmYWtl"
        );
    }

    #[test]
    fn reject_invalid_private_destinations_without_fallback_or_environment_expansion() {
        for item in [
            "http://example.test",
            "https://u:secret@example.test",
            "https://example.test?q=1",
            "https://example.test/${HOME}",
            "",
            "file:///tmp/test",
        ] {
            let mut config = Config::default();
            config
                .merge("registry=https://example.test", Source::User)
                .unwrap();
            let err = config
                .merge(&format!("@org:registry={item}"), Source::RegistryOnly)
                .unwrap_err();
            assert!(!err.message.contains("secret"));
        }
        let mut config = Config::default();
        config
            .merge(
                "registry=https://example.test/\n//example.test/:_authToken=${HOME}",
                Source::RegistryOnly,
            )
            .unwrap();
        assert!(config.endpoint("pkg").unwrap().1.is_none());
        assert!(Config::default().endpoint("pkg").is_err());
    }

    #[test]
    fn refuses_config_links_and_reads_project_then_runtime_for_each_check() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let cwd = root.join("bin");
        let file = root.join(".npmrc");
        fs::write(
            &file,
            "registry=http://127.0.0.1:3000/root\n@org:registry=http://127.0.0.1:3000/scope",
        )
        .unwrap();
        assert!(Config::load(&root, Some(&cwd), None).is_err());
        fs::create_dir(&cwd).unwrap();
        let extra = cwd.join(".npmrc");
        symlink(&file, &extra).unwrap();
        assert!(Config::load(&root, Some(&cwd), None).is_err());
        fs::remove_file(&extra).unwrap();
        fs::hard_link(&file, &extra).unwrap();
        assert!(Config::load(&root, Some(&cwd), None).is_err());
        fs::remove_file(&extra).unwrap();
        for source in ["bin1", "bin2"] {
            fs::write(&extra, format!("registry=http://127.0.0.1:3000/{source}")).unwrap();
            let config = Config::load(&root, Some(&cwd), None).unwrap();
            assert_eq!(
                config.endpoint("pkg").unwrap().0.path(),
                format!("/{source}/pkg")
            );
            assert_eq!(
                config.endpoint("@org/lib").unwrap().0.path(),
                "/scope/%40org%2Flib"
            );
        }
    }
}
