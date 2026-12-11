//! Render private loopback sites from stored records. Runtime sockets are supplied by
//! their native service owners. The UI never supplies Nginx syntax or a socket path.
use crate::{Site, SiteList};
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeSet,
    fmt::Write,
    path::{Path, PathBuf},
};

pub struct VirtualHosts {
    pub text: String,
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

fn site_config(site: &Site, socket: Option<&Path>) -> Result<String> {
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
    writeln!(config, "# FlyEnv site {}\nserver {{", site.id).unwrap();
    writeln!(config, "    listen 127.0.0.1:{};", draft.http_port).unwrap();
    if draft.use_ssl && draft.https_port != 0 {
        writeln!(config, "    listen 127.0.0.1:{} ssl;", draft.https_port).unwrap();
        writeln!(config, "    ssl_certificate {};", argument(&draft.cert)?).unwrap();
        writeln!(config, "    ssl_certificate_key {};", argument(&draft.key)?).unwrap();
        config.push_str("    ssl_protocols TLSv1.2 TLSv1.3;\n");
    }
    let names = draft.names().collect::<Vec<_>>().join(" ");
    writeln!(config, "    server_name {names};").unwrap();
    writeln!(config, "    root {};", argument(&draft.root)?).unwrap();
    config.push_str("    index index.php index.html index.htm default.html;\n");
    config.push_str("    location ~ /\\.(?!well-known/) { return 404; }\n");
    config.push_str("    location / { try_files $uri $uri/ =404; }\n");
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
        )
        .unwrap();
        config.push_str("    }\n");
    }
    // Keep all PHP source suffixes private. The preceding handler receives .php only.
    config.push_str("    location ~* \\.(?:php[0-9s]?|phtml|phar)(?:/|$) { return 404; }\n");
    config.push_str("}\n");
    Ok(config)
}

pub fn render_nginx(
    list: &SiteList,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> VirtualHosts {
    let mut hosts = VirtualHosts {
        text: String::new(),
        warnings: Vec::new(),
        ports: BTreeSet::new(),
    };
    for site in &list.items {
        let rendered = (|| {
            let socket = site.draft.php_runtime().map(&socket_for).transpose()?;
            site_config(site, socket.as_deref())
        })();
        match rendered {
            Ok(config) => {
                hosts.text.push_str(&config);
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
