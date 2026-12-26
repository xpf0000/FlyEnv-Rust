//! Render private loopback sites from stored records. Runtime sockets are supplied by
//! their native service owners. Only compiled-in PHP templates supply rewrite directives.
use crate::{Site, SiteList};
use flyenv_shared::{Error, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::{Path, PathBuf},
    sync::LazyLock,
};

// The text doubles as a selection key for compatibility with FlyEnv's
// host.nginx.rewrite. Never interpolate a request or an on-disk snippet.
pub(super) fn preset(value: &str) -> Option<&'static str> {
    #[derive(serde::Deserialize)]
    struct Framework {
        rewrite: Option<String>,
    }
    static PRESETS: LazyLock<Option<BTreeSet<String>>> = LazyLock::new(|| {
        let templates: BTreeMap<String, Framework> =
            serde_json::from_str(include_str!("../../../../contracts/php-templates.json")).ok()?;
        Some(
            templates
                .into_values()
                .filter_map(|template| template.rewrite)
                .filter(|text| !text.is_empty())
                .collect(),
        )
    });
    PRESETS.as_ref()?.get(value).map(String::as_str)
}

pub struct VirtualHosts {
    pub text: flyenv_module_api::sites::NginxSiteText,
    pub warnings: Vec<String>,
    pub ports: BTreeSet<u16>,
}

fn argument(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .filter(|value| {
            !value.is_empty() && !value.contains('$') && !value.chars().any(char::is_control)
        })
        .ok_or_else(|| Error::new("path", "Nginx cannot use this filesystem path"))?;
    Ok(format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

fn site_config(
    site: &Site,
    socket: Option<&Path>,
    logs: Option<&Path>,
    directives: &str,
) -> Result<String> {
    let draft = &site.draft;
    draft.check_render_paths()?;
    let paths = std::iter::once(&draft.root)
        .chain((draft.use_ssl && draft.https_port != 0).then_some(&draft.cert))
        .chain((draft.use_ssl && draft.https_port != 0).then_some(&draft.key));
    for path in paths {
        if path.canonicalize()? != *path {
            return Err(Error::new(
                "ownership",
                "The saved site path changed. Select it again.",
            ));
        }
    }
    let mut config = String::new();
    writeln!(config, "# FlyEnv site {}\nserver {{", site.id)?;
    writeln!(config, "    listen 127.0.0.1:{};", draft.http_port)?;
    if draft.use_ssl && draft.https_port != 0 {
        writeln!(config, "    listen 127.0.0.1:{} ssl;", draft.https_port)?;
        writeln!(config, "    ssl_certificate {};", argument(&draft.cert)?)?;
        writeln!(config, "    ssl_certificate_key {};", argument(&draft.key)?)?;
        config.push_str("    ssl_protocols TLSv1.2 TLSv1.3;\n");
    }
    if let Some(logs) = logs {
        if !crate::store::valid_id(&site.id) || logs.canonicalize()? != logs {
            return Err(Error::new("ownership", "Invalid Nginx site log owner"));
        }
        for (directive, suffix) in [("access_log", ".log"), ("error_log", ".error.log")] {
            let path = logs.join(format!("{}{suffix}", site.id));
            if path.try_exists()? || path.is_symlink() {
                flyenv_core::files::checked_private_file(&path, logs)?;
            }
            writeln!(config, "    {directive} {};", argument(&path)?)?;
        }
    }
    let names = draft.names().collect::<Vec<_>>().join(" ");
    writeln!(config, "    server_name {names};")?;
    writeln!(config, "    root {};", argument(&draft.root)?)?;
    for directive in directives.lines() {
        writeln!(config, "    {directive}")?;
    }
    config.push_str("    location ~ /\\.(?!well-known/) { return 404; }\n");
    if let Some(value) = draft
        .nginx_rewrite
        .as_deref()
        .filter(|text| !text.is_empty())
    {
        let rewrite = preset(value)
            .ok_or_else(|| Error::new("rewrite", "Unknown PHP project rewrite preset"))?;
        config.push_str("    ");
        config.push_str(rewrite);
        config.push('\n');
    } else {
        config.push_str("    location / { try_files $uri $uri/ =404; }\n");
    }
    if let Some(socket) = socket {
        config.push_str("    location ~* \\.php$ {\n");
        config.push_str("        try_files $uri =404;\n");
        config.push_str(
            "        fastcgi_param SCRIPT_FILENAME $document_root$fastcgi_script_name;\n",
        );
        config.push_str("        fastcgi_param QUERY_STRING $query_string;\n");
        config.push_str("        fastcgi_param REQUEST_METHOD $request_method;\n");
        config.push_str("        fastcgi_param REQUEST_URI $request_uri;\n");
        config.push_str("        fastcgi_param CONTENT_TYPE $content_type;\n");
        config.push_str("        fastcgi_param CONTENT_LENGTH $content_length;\n");
        config.push_str("        fastcgi_param SCRIPT_NAME $fastcgi_script_name;\n");
        config.push_str("        fastcgi_param HTTPS $https if_not_empty;\n");
        writeln!(
            config,
            "        fastcgi_pass {};",
            argument(&PathBuf::from(format!("unix:{}", socket.display())))?
        )?;
        config.push_str("    }\n");
    }
    // Keep all PHP source suffixes private. The preceding handler receives .php only.
    config.push_str("    location ~* \\.(?:php[0-9s]?|phtml|phar)(?:/|$) { return 404; }\n");
    config.push_str("}\n");
    Ok(config)
}

pub fn render_nginx(
    list: &SiteList,
    logs: Option<&Path>,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> VirtualHosts {
    let mut hosts = VirtualHosts {
        text: Default::default(),
        warnings: Vec::new(),
        ports: BTreeSet::new(),
    };
    for site in list.items.iter().filter(|site| !site.legacy_review) {
        #[cfg(target_os = "macos")]
        if let Some(version) = site.draft.php_version {
            hosts.text.php_versions.push(version);
        }
        let rendered = (|| {
            let socket = site.draft.php_runtime().map(&socket_for).transpose()?;
            site_config(
                site,
                socket.as_deref(),
                logs,
                list.directives(&site.id, crate::VhostEngine::Nginx),
            )
        })();
        match rendered {
            Ok(config) => {
                hosts.text.include.push_str(&config);
                hosts.ports.insert(site.draft.http_port);
                if site.draft.use_ssl && site.draft.https_port != 0 {
                    hosts.ports.insert(site.draft.https_port);
                }
            }
            Err(error) => hosts
                .warnings
                .push(format!("{}: {}", site.draft.name, error.message)),
        }
    }
    hosts
}

#[cfg(test)]
mod rewrite_tests;
