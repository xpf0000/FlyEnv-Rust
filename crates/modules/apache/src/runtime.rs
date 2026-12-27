use super::{ApacheModule, document::Settings};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use tempfile::TempDir;

pub(super) struct Runtime {
    pub directory: TempDir,
    pub bin: PathBuf,
    pub port: u16,
    pub listeners: std::collections::BTreeSet<u16>,
    pub site_signature: String,
    pub site_ids: Vec<String>,
}

impl Runtime {
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(&self.bin);
        cmd.arg("-d")
            .arg(self.directory.path())
            .arg("-f")
            .arg(self.directory.path().join("httpd.conf"))
            .current_dir(self.directory.path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C");
        cmd
    }
    pub fn validate(&self) -> Result<String> {
        let output = isolated_output(self.command().arg("-t"), Duration::from_secs(5), || Ok(()))?;
        if !output.status.success() {
            return Err(Error::new(
                "config",
                String::from_utf8_lossy(&output.stderr).trim(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
fn quoted(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .filter(|s| {
            !s.chars()
                .any(|c| c.is_control() || matches!(c, '"' | '\\' | '$'))
        })
        .ok_or_else(|| {
            Error::new(
                "path",
                "Apache needs a path representable in its configuration",
            )
        })?;
    Ok(format!("\"{value}\""))
}

fn modules(bin: &Path, sites: &super::SiteConfiguration) -> Result<String> {
    let prefix = bin
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| Error::new("installation", "Invalid Apache installation"))?;
    let mut roots = vec![
        prefix.join("lib/httpd/modules"),
        prefix.join("modules"),
        prefix.join("lib/apache2/modules"),
        prefix.join("libexec/apache2"),
    ];
    if bin == Path::new("/usr/sbin/httpd") && cfg!(target_os = "macos") {
        roots.insert(0, PathBuf::from("/usr/libexec/apache2"));
    }
    let built = isolated_output(
        Command::new(bin)
            .arg("-l")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C"),
        Duration::from_secs(5),
        || Ok(()),
    )?;
    if !built.status.success() {
        return Err(Error::new(
            "installation",
            "Apache could not list its built-in modules",
        ));
    }
    let text = String::from_utf8_lossy(&built.stdout);
    let names: Vec<_> = text.lines().map(str::trim).collect();
    let mut out = String::new();
    let mut needed = vec!["mpm_event", "authz_core", "unixd", "log_config", "dir"];
    if !sites.certificates.is_empty() || sites.proxy_tls {
        needed.push("ssl");
    }
    if sites.fastcgi || sites.proxy_http {
        needed.push("proxy");
    }
    if sites.proxy_http {
        needed.extend(["proxy_http", "headers"]);
    }
    if sites.fastcgi {
        needed.push("proxy_fcgi");
    }
    // The original FlyEnv httpd.conf supplies these modules to vhosts and
    // .htaccess. A minimal distribution can still serve a site that doesn't
    // use them. Let httpd itself report a missing directive when required.
    if !sites.content.trim().is_empty() {
        for name in [
            "authz_host",
            "alias",
            "filter",
            "deflate",
            "headers",
            "rewrite",
            "env",
            "setenvif",
        ] {
            if !needed.contains(&name)
                && roots
                    .iter()
                    .any(|dir| dir.join(format!("mod_{name}.so")).is_file())
            {
                needed.push(name);
            }
        }
    }
    for name in needed {
        if names.contains(&format!("mod_{name}.c").as_str())
            || (name == "mpm_event"
                && names.iter().any(|n| {
                    matches!(
                        *n,
                        "event.c"
                            | "prefork.c"
                            | "worker.c"
                            | "mod_mpm_prefork.c"
                            | "mod_mpm_worker.c"
                    )
                }))
        {
            continue;
        }
        let filename = format!("mod_{name}.so");
        let path = roots
            .iter()
            .find_map(|dir| {
                let dir = dir.canonicalize().ok()?;
                let file = dir.join(&filename);
                (file.is_file() && file.canonicalize().ok().as_deref() == Some(file.as_path()))
                    .then_some(file)
            })
            .ok_or_else(|| {
                Error::new(
                    "installation",
                    format!("Missing {filename} for the selected Apache"),
                )
            })?;
        out.push_str(&format!("LoadModule {name}_module {}\n", quoted(&path)?));
    }
    Ok(out)
}

impl ApacheModule {
    fn server_body(&self, web: &Path) -> Result<String> {
        let document_root = quoted(web)?;
        let errors = quoted(&self.log_path("error")?)?;
        let access = quoted(&self.log_path("access")?)?;
        Ok(format!(
            r#"ServerName 127.0.0.1
PidFile "httpd.pid"
ErrorLog {errors}
CustomLog {access} "%h %l %u %t \"%r\" %>s %b"

DocumentRoot {document_root}
DirectoryIndex index.html
<Directory />
    Require all denied
</Directory>
<Directory {document_root}>
    AllowOverride None
    Options None
    Require all granted
</Directory>
"#
        ))
    }

    pub(super) fn prepare(&self, bin: &Path, settings: &Settings) -> Result<Runtime> {
        self.verified_bin(bin)?;
        let base = self.owner.create_subdirectory(Path::new("runtime"))?;
        let directory = tempfile::Builder::new().prefix("run-").tempdir_in(base)?;
        let run = directory.path();
        let web = self.owner.create_subdirectory(Path::new("www"))?;
        flyenv_core::files::checked_private_file(&web.join("index.html"), &self.owner.path)?;
        let plan = self.registered_sites()?;
        let sites = plan.sites;
        for (id, cert, key) in plan.credentials {
            use std::os::unix::fs::OpenOptionsExt;
            for (ext, bytes) in [("crt", cert), ("key", key)] {
                fs::File::options()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(run.join(format!("tls-{id}.{ext}")))?
                    .write_all(&bytes)?;
            }
        }
        if sites.listeners.contains_key(&settings.port) {
            return Err(Error::new(
                "port",
                "An Apache site uses the private service homepage port",
            ));
        }
        let mut text = modules(bin, &sites)?;
        let run_path = quoted(run)?;
        text.push_str(&format!("ServerRoot {run_path}\nDefaultRuntimeDir {run_path}\nListen 127.0.0.1:{}\nLogLevel {}\n",settings.port,settings.level));
        text.push_str(&self.server_body(&web)?);
        if !sites.content.trim().is_empty() {
            text.push_str(
                r#"LogFormat "%h %l %u %t \"%r\" %>s %b \"%{Referer}i\" \"%{User-Agent}i\"" combined
"#,
            );
        }
        text.push_str(&settings.common);
        for (port, tls) in &sites.listeners {
            if sites.content.lines().any(|line| {
                let mut words = line.split_whitespace();
                words
                    .next()
                    .is_some_and(|word| word.eq_ignore_ascii_case("Listen"))
                    && words
                        .next()
                        .and_then(|s| s.rsplit(':').next()?.parse::<u16>().ok())
                        == Some(*port)
            }) {
                continue;
            }
            text.push_str(&format!(
                "Listen 127.0.0.1:{port} {}\n",
                if *tls { "https" } else { "http" }
            ));
        }
        text.push_str(&sites.content);
        let mut listeners: std::collections::BTreeSet<_> =
            sites.listeners.keys().copied().collect();
        listeners.insert(settings.port);
        let mut file = fs::File::create_new(run.join("httpd.conf"))?;
        file.write_all(text.as_bytes())?;
        Ok(Runtime {
            directory,
            bin: bin.to_owned(),
            port: settings.port,
            listeners,
            site_signature: plan.signature,
            site_ids: sites.ids,
        })
    }
}
