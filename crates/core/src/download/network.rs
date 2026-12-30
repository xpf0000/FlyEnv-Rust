//! Per-application package network preferences. Worker threads inherit the
//! owning profile explicitly. No process-wide environment is ever modified.
use flyenv_module_api::package_catalog::PackageSource;
use reqwest::{Client, ClientBuilder, Proxy, Url};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

#[derive(Default)]
struct Values {
    proxy: BTreeMap<String, String>,
    endpoint: Option<Url>,
    // Some(empty) means the user explicitly restored the default source.
    #[cfg(target_os = "macos")]
    brew: Option<BTreeMap<String, String>>,
}

#[derive(Default, Clone)]
pub struct NetworkProfile(Arc<RwLock<Values>>);

thread_local! {
    static ACTIVE: RefCell<Option<NetworkProfile>> = const { RefCell::new(None) };
}

impl NetworkProfile {
    pub fn set_proxy(&self, pairs: Vec<(String, String)>) {
        let mut entries = BTreeMap::new();
        let mut first = None;
        for (name, value) in pairs {
            if !matches!(
                name.to_ascii_lowercase().as_str(),
                "https_proxy" | "http_proxy" | "all_proxy" | "no_proxy"
            ) || value.contains('\0')
            {
                continue;
            }
            if first.is_none() && value.contains("://") {
                first = Some(name.clone());
            }
            entries.insert(name, value);
        }
        // Axios takes protocol, hostname and port only. Never send embedded
        // credentials from the copyable shell command as proxy authentication.
        let endpoint = first.and_then(|name| {
            let mut url = Url::parse(&entries[&name]).ok()?;
            if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
                return None;
            }
            url.set_username("").ok()?;
            url.set_password(None).ok()?;
            url.set_path("");
            url.set_query(None);
            url.set_fragment(None);
            Some(url)
        });
        let mut values = self.0.write().unwrap_or_else(|p| p.into_inner());
        values.proxy = entries;
        values.endpoint = endpoint;
    }

    #[cfg(target_os = "macos")]
    pub fn set_brew_source(&self, exports: &BTreeMap<String, String>) {
        let mirrors = flyenv_platform::macos_login::HOMEBREW_MIRROR_KEYS
            .into_iter()
            .filter_map(|key| Some((key.to_owned(), exports.get(key)?.clone())))
            .collect();
        self.0.write().unwrap_or_else(|p| p.into_inner()).brew = Some(mirrors);
    }

    pub(crate) fn current() -> Self {
        ACTIVE.with_borrow(Clone::clone).unwrap_or_default()
    }

    pub fn run<T>(&self, work: impl FnOnce() -> T) -> T {
        struct Restore(Option<NetworkProfile>);
        impl Drop for Restore {
            fn drop(&mut self) {
                ACTIVE.replace(self.0.take());
            }
        }
        let _restore = Restore(ACTIVE.replace(Some(self.clone())));
        work()
    }
}

pub fn client_builder() -> ClientBuilder {
    let profile = NetworkProfile::current();
    let endpoint = profile
        .0
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .endpoint
        .clone();
    let builder = Client::builder();
    match endpoint.and_then(|url| Proxy::all(url).ok()) {
        Some(proxy) => builder.proxy(proxy),
        None => builder,
    }
}

/// Capture the admitted app proxy before leaving the request thread. The
/// caller explicitly chooses the command. Do not change other PTYs or echo
/// these values in a shell script, command preview or history.
pub fn proxy_environment() -> BTreeMap<String, String> {
    let profile = NetworkProfile::current();
    let values = profile.0.read().unwrap_or_else(|p| p.into_inner());
    values.proxy.clone()
}

/// Only for the package manager's own commands. Never apply these to a
/// service, a privileged maintenance command or an unrelated user terminal.
pub fn package_environment(source: PackageSource) -> BTreeMap<String, String> {
    #[cfg(target_os = "macos")]
    if source == PackageSource::Brew {
        let profile = NetworkProfile::current();
        let values = profile.0.read().unwrap_or_else(|p| p.into_inner());
        let mut environment = values.proxy.clone();
        environment.extend(
            values
                .brew
                .clone()
                .unwrap_or_else(flyenv_platform::macos_login::homebrew_mirrors),
        );
        return environment;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = source;
    proxy_environment()
}
