//! Unix Apache/index.ts #resetConf. Keep the installed file intact except for
//! FlyEnv's explicit substitutions. This document is never a command template.
use super::{ApacheModule, document::initialize};
use flyenv_core::files;
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use regex::{NoExpand, Regex};
use sha2::{Digest, Sha256};
use std::{
    fs::File, io::Read, os::unix::fs::OpenOptionsExt, path::Path, process::Command, time::Duration,
};

fn quoted_value<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let value = text.split_once(prefix)?.1.split_once('"')?.0;
    (!value.is_empty()).then_some(value)
}

fn installed(bin: &Path, prefix: &Path) -> Result<String> {
    let output = isolated_output(
        Command::new(bin)
            .arg("-V")
            .current_dir(bin.parent().unwrap_or(prefix))
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C"),
        Duration::from_secs(5),
        || Ok(()),
    )?;
    if !output.status.success() {
        return Err(Error::new(
            "installation",
            format!(
                "httpd -V failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    let banner = String::from_utf8_lossy(&output.stdout);
    let file = quoted_value(&banner, "SERVER_CONFIG_FILE=\"")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::new("installation", "httpd -V did not report SERVER_CONFIG_FILE"))?;
    let path = prefix.join(file).canonicalize()?;
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)?;
    let mut source = String::new();
    if !file.metadata()?.is_file()
        || file
            .take(files::MAX_CONFIG + 1)
            .read_to_string(&mut source)? as u64
            > files::MAX_CONFIG
    {
        return Err(Error::new(
            "config",
            "Expected a regular Apache configuration up to 8 MiB",
        ));
    }
    Ok(source)
}

fn substitute(text: &mut String, prefix: &str, path: &Path) -> bool {
    let Some(value) = quoted_value(text, prefix) else {
        return false;
    };
    let Some(offset) = text.find(prefix).map(|pos| pos + prefix.len()) else {
        return false;
    };
    text.replace_range(offset..offset + value.len(), &path.to_string_lossy());
    true
}

fn adapt(source: &str, prefix: &Path, root: &Path, vhosts: &Path) -> Result<String> {
    let pattern = |s: &str| Regex::new(s).map_err(|e| Error::new("config", e));
    let uncomment = pattern(
        r"#.*(LoadModule (?:headers|deflate|proxy|proxy_fcgi|ssl|access_compat|rewrite)_module|ServerName www\.)",
    )?;
    let mut text = format!("Timeout 120\n{}", uncomment.replace_all(source, "$1"));
    substitute(
        &mut text,
        "CustomLog \"",
        &root.join("common/logs/access_log"),
    );
    substitute(
        &mut text,
        "ErrorLog \"",
        &root.join("common/logs/error_log"),
    );
    substitute(&mut text, "Define SRVROOT \"", prefix);
    for key in ["User", "Group"] {
        text = pattern(&format!("\n{key} _www.*?\n"))?
            .replace(&text, NoExpand(&format!("\n#{key} _www\n")))
            .into_owned();
    }
    if !pattern(r"\n\s*Mutex ")?.is_match(&text) {
        text.insert_str(0, "Mutex posixsem default\n");
    }
    text.push_str(&format!(
        "\nPidFile \"{}\"\nIncludeOptional \"{}\"",
        root.join("httpd.pid").display(),
        vhosts.join("*.conf").display()
    ));
    if text.len() as u64 > files::MAX_CONFIG {
        return Err(Error::new("config", "Apache configuration exceeds 8 MiB"));
    }
    Ok(text)
}

fn publish(path: &Path, root: &Path, text: &str) -> Result<()> {
    if !path.try_exists()? && !path.is_symlink() {
        return initialize(path, text.as_bytes());
    }
    let current = files::read_config(&files::checked_private_file(path, root)?, root)?;
    if current.text != text {
        files::save_private_config(path, root, text, &current.revision)?;
    }
    Ok(())
}

// Previous native builds keyed user documents by SHA-256. Carry a changed
// private document forward once, without ever using it as the default.
fn previous_edit(root: &Path, bin: &Path) -> Result<Option<String>> {
    let key = format!("{:x}", Sha256::digest(bin.as_os_str().as_encoded_bytes()));
    let path = root.join("common/conf").join(format!("{key}.conf"));
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(None);
    }
    let read = |p: &Path| files::read_config(&files::checked_private_file(p, root)?, root);
    let old = read(&path)?.text;
    if old
        == "# FlyEnv private Apache configuration\nListen 127.0.0.1:18089\nLogLevel warn\nTimeout 120\n"
        || old == "# FlyEnv private Apache configuration\nListen 127.0.0.1:18089\nLogLevel warn\n"
    {
        return Ok(None);
    }
    let previous = path.with_extension("default.conf");
    let editable = if let Some((head, _)) =
        old.split_once("\n# FlyEnv managed server settings (read-only)\n")
    {
        if previous.try_exists()? && read(&previous)?.text == old {
            return Ok(None);
        }
        head
    } else {
        &old
    };
    super::document::parse(editable)?;
    Ok(Some(editable.to_owned()))
}

impl ApacheModule {
    pub(super) fn reset_config(&self, bin: &Path) -> Result<()> {
        let path = self.config_location(bin)?;
        self.owner.create_subdirectory(Path::new("common/conf"))?;
        let backup = path.with_extension("default.conf");
        let prefix = self.install_dir(bin)?;
        if path.try_exists()? || path.is_symlink() {
            let main = files::read_config(
                &files::checked_private_file(&path, &self.owner.path)?,
                &self.owner.path,
            )?;
            let mut text = main.text.clone();
            if substitute(&mut text, "Define SRVROOT \"", &prefix) {
                if text != main.text {
                    files::save_private_config(&path, &self.owner.path, &text, &main.revision)?;
                }
                publish(&backup, &self.owner.path, &text)?;
            }
            return Ok(());
        }
        let source = installed(bin, &prefix)?;
        self.verified_bin(bin)?;
        let base = self
            .owner
            .path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing data root"))?;
        let mut vhosts = base.to_owned();
        for part in ["vhost", "apache"] {
            vhosts.push(part);
            if vhosts.is_symlink() {
                return Err(Error::new("ownership", vhosts.display()));
            }
            std::fs::create_dir_all(&vhosts)?;
        }
        let text = adapt(&source, &prefix, &self.owner.path, &vhosts)?;
        let existing = previous_edit(&self.owner.path, bin)?;
        publish(&backup, &self.owner.path, &text)?;
        initialize(&path, existing.as_deref().unwrap_or(&text).as_bytes())
    }
}

#[test]
fn retains_installed_text_and_changes_only_original_targets() {
    let source = "# Alpha\nDefine SRVROOT \"old\"\nMutex file default\n# LoadModule proxy_module xyz\n#LoadModule proxy_http_module abc\nUser _www\nGroup _www\n#ServerName www.test\nErrorLog \"error\"\nCustomLog \"first\" common\nCustomLog \"second\" combined\nInclude conf/extra.conf\n";
    let actual = adapt(
        source,
        Path::new("/opt/test"),
        Path::new("/app/apache"),
        Path::new("/app/vhost/apache"),
    )
    .unwrap();
    assert_eq!(
        actual,
        "Timeout 120\n# Alpha\nDefine SRVROOT \"/opt/test\"\nMutex file default\nLoadModule proxy_module xyz\n#LoadModule proxy_http_module abc\n#User _www\n#Group _www\nServerName www.test\nErrorLog \"/app/apache/common/logs/error_log\"\nCustomLog \"/app/apache/common/logs/access_log\" common\nCustomLog \"second\" combined\nInclude conf/extra.conf\n\nPidFile \"/app/apache/httpd.pid\"\nIncludeOptional \"/app/vhost/apache/*.conf\""
    );
}
