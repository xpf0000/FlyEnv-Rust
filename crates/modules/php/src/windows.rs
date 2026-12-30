//! Php.win/index.ts: the scanned CGI program is the row key. Its CLI and
//! the optional ini preparation are independent of the Unix FPM lifecycle.
mod documents;
pub use documents::{FileAccess, FileRole, PhpModule, Readback, Resume, Write};
use flyenv_core::windows_installations::{ProjectSource, Source, project_manifest};
use flyenv_module_api::{module::ModuleManifest, service::Installation};
use flyenv_platform::discovery::windows::{probe, version_output};
use flyenv_platform::{
    discovery::version_components, scan::ScanPermit, version_cache::Fingerprint,
};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{fs, io::Write as _, path::Path, time::Duration};

#[derive(Default)]
pub struct Php;
impl Source for Php {
    const MODULE: ModuleManifest = project_manifest("php");
    const FILE: &'static str = "php-cgi.exe";
    const RULE: &'static str = "php/windows-cgi/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        let out = version_output(
            permit.command_output(probe(bin).args(["-n", "-v"]), Duration::from_secs(5))?,
        );
        let text = String::from_utf8_lossy(&out.stdout);
        parse(&text)
            .filter(|_| out.status.success())
            .map(str::to_owned)
            .ok_or_else(|| Error::new("version", "The executable did not report a PHP version"))
    }
    fn companions(item: &mut Installation) {
        let php = item.bin.with_file_name("php.exe");
        if php.canonicalize().as_ref().is_ok_and(|p| p == &php) && Fingerprint::read(&php).is_ok() {
            item.paths.insert("phpBin".into(), php);
        }
    }
    fn command(item: &Installation) -> Option<&Path> {
        item.paths.get("phpBin").map(|p| p.as_path())
    }
    fn committed(owner: &ManagedDirectory, item: &Installation) -> Result<()> {
        initialize(owner, &item.install_dir)
    }
}

// The service table keeps php-cgi.exe. Only the CLI from that same
// installation may be selected in a project, and its banner must agree.
impl ProjectSource for Php {
    fn check_binding(
        cache: &flyenv_platform::version_cache::VersionCache,
        item: &Installation,
        bin: &Path,
    ) -> Result<()> {
        let banner = format!("PHP {} (cli)", item.version);
        cache.version(
            bin,
            "php/windows-cli/-n/-v/1",
            || Ok(()),
            |value| value == item.version,
            |path| -> Result<String> {
                let mut command = probe(path);
                command.args(["-n", "-v"]).env("PHP_INI_SCAN_DIR", "");
                let scans = flyenv_platform::scan::ScanControl::default();
                let output = scans
                    .start()?
                    .command_output(&mut command, Duration::from_secs(5))?;
                if !output.status.success() || !output.stdout.starts_with(banner.as_bytes()) {
                    return Err(Error::new("version", format!("Expected {banner}")));
                }
                Ok(item.version.clone())
            },
        )?;
        Ok(())
    }
}

fn parse(text: &str) -> Option<&str> {
    text.match_indices("PHP ")
        .filter_map(|(at, _)| text[at + 4..].split_once(' ').map(|s| s.0))
        .find(|s| version_components(s).is_some())
}

const DLLS: &[&str] = &[
    "php_redis.dll",
    "php_xdebug.dll",
    "php_mongodb.dll",
    "php_memcache.dll",
    "php_pdo_sqlsrv.dll",
    "php_openssl.dll",
    "php_curl.dll",
    "php_gd.dll",
    "php_fileinfo.dll",
    "php_zip.dll",
    "php_mbstring.dll",
    "php_mysqli.dll",
    "php_pdo_mysql.dll",
    "php_pdo_odbc.dll",
    "php_intl.dll",
    "php_exif.dll",
    "php_simplexml.dll",
    "php_xml.dll",
    "php_dom.dll",
    "php_xmlreader.dll",
    "php_xmlwriter.dll",
    "php_json.dll",
    "php_bcmath.dll",
    "php_sodium.dll",
    "php_soap.dll",
    "php_ldap.dll",
    "php_imap.dll",
    "php_sockets.dll",
    "php_pdo_pgsql.dll",
    "php_pdo_sqlite.dll",
    "php_sqlite3.dll",
    "php_iconv.dll",
    "php_ftp.dll",
    "php_gettext.dll",
    "php_shmop.dll",
];

// IniParse.set keeps semicolon comments. Existing active and hash-prefixed
// directives are replaced in place, absent ones follow the PHP header.
fn directive(text: &str, key: &str, value: &str) -> String {
    let mut changed = false;
    let mut next = String::new();
    for line in text.split_inclusive('\n') {
        if line
            .trim_start_matches(|c: char| c == '#' || c.is_whitespace())
            .strip_prefix(key)
            .is_some_and(|rest| !rest.trim_end_matches('\n').is_empty())
        {
            next.push_str(value);
            next.push('\n');
            changed = true;
        } else {
            next.push_str(line)
        }
    }
    if changed {
        return next;
    }
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if !line.trim_start().starts_with([';', '#']) && line.contains("[PHP]") {
            next.replace_range(at..at + line.len(), &format!("[PHP]\n{value}\n"));
            return next;
        }
        at += line.len();
    }
    format!("{}\n[PHP]\n{value}\n", text.trim())
}

fn publish(path: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing installation directory"))?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    if replace && path.try_exists()? {
        flyenv_core::files::checked_private_file(path, parent)?;
        tmp.persist(path).map_err(|e| e.error)?;
    } else {
        tmp.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

fn initialize(owner: &ManagedDirectory, dir: &Path) -> Result<()> {
    let ini = dir.join("php.ini");
    if ini.try_exists()? {
        return Ok(());
    }
    if dir.canonicalize()? != dir {
        return Err(Error::new("ownership", "The PHP directory changed"));
    }
    let template = ["php.ini-development", "php.ini-production"]
        .into_iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
        .ok_or_else(|| Error::new("missing", "Missing PHP ini template"))?;
    let path = flyenv_core::files::checked_private_file(&template, dir)?;
    let mut content = fs::read_to_string(path)?.replacen(
        ";extension_dir = \"ext\"",
        "extension_dir = \"ext\"",
        1,
    );
    for &name in DLLS {
        if dir.join("ext").join(name).is_file() {
            content.push_str(if name == "php_xdebug.dll" {
                "\nzend_extension="
            } else {
                "\nextension="
            });
            content.push_str(name)
        }
    }
    let ca = ca_path(owner)?;
    let path = ca
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid CA path"))?;
    let path = flyenv_platform::discovery::windows::external_path(path).replace('\\', "/");
    content = content
        .replacen(";curl.cainfo =", &format!("curl.cainfo = \"{path}\""), 1)
        .replacen(";openssl.cafile=", &format!("openssl.cafile=\"{path}\""), 1)
        .replace("\r\n", "\n");
    for (key, value) in [
        ("user_ini.filename", ""),
        ("max_execution_time", "120"),
        ("max_input_time", "120"),
        ("memory_limit", "256M"),
        ("post_max_size", "200M"),
        ("upload_max_filesize", "200M"),
    ] {
        content = directive(&content, key, &format!("{key} = {value}"));
    }
    publish(&ini, content.as_bytes(), false)?;
    publish(&dir.join("php.ini.default"), content.as_bytes(), true)
}

fn ca_path(owner: &ManagedDirectory) -> Result<std::path::PathBuf> {
    let ca = owner
        .create_subdirectory(Path::new("CA"))?
        .join("cacert.pem");
    if !ca.try_exists()? {
        publish(&ca, include_bytes!("cacert.pem"), false)?
    }
    let ca = flyenv_core::files::checked_private_file(&ca, &owner.path)?;
    Ok(ca)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_reports_cgi_and_initializes_ini_once_after_the_write() {
        assert_eq!(parse("PHP 8.4.6 (cgi-fcgi) (built: now)"), Some("8.4.6"));
        assert_eq!(parse("PHP 8.4.6-dev (cgi-fcgi)"), None);
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let owner = ManagedDirectory::open(&root, "php").unwrap();
        let dir = root.join("app/php");
        fs::create_dir_all(dir.join("ext")).unwrap();
        for name in ["php_xdebug.dll", "php_curl.dll", "php_unknown.dll"] {
            fs::write(dir.join("ext").join(name), "").unwrap();
        }
        fs::write(dir.join("php.ini-production"), "prod").unwrap();
        fs::write(dir.join("php.ini-development"),"[PHP]\r\n;extension_dir = \"ext\"\r\n;memory_limit = 64M\r\n#memory_limit = 128M\r\n;curl.cainfo =\r\n;openssl.cafile=\r\n").unwrap();
        initialize(&owner, &dir).unwrap();
        let text = fs::read_to_string(dir.join("php.ini")).unwrap();
        assert_eq!(
            text,
            fs::read_to_string(dir.join("php.ini.default")).unwrap()
        );
        for expected in [
            "[PHP]\nupload_max_filesize = 200M",
            ";memory_limit = 64M\nmemory_limit = 256M",
            "extension_dir = \"ext\"",
            "zend_extension=php_xdebug.dll\nextension=php_curl.dll",
            "curl.cainfo = \"",
            "openssl.cafile=\"",
            "/CA/cacert.pem\"",
        ] {
            assert!(text.contains(expected), "missing {expected}");
        }
        assert!(!text.contains("php_unknown") && !text.contains('\r'));
        fs::write(dir.join("php.ini"), "mine").unwrap();
        fs::remove_file(dir.join("php.ini.default")).unwrap();
        initialize(&owner, &dir).unwrap();
        assert_eq!(fs::read(dir.join("php.ini")).unwrap(), b"mine");
        assert!(!dir.join("php.ini.default").exists());
    }
}

#[cfg(all(test, unix))]
#[test]
fn projects_require_the_matching_windows_cli_and_preserve_the_service_identity() {
    use flyenv_core::{language_projects::ProjectRuntime, windows_installations::Projects};
    use flyenv_platform::version_cache::VersionCache;
    use std::{os::unix::fs::PermissionsExt, sync::Arc};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = Projects::<Php>::new(
        &root,
        Arc::new(VersionCache::new(root.join("cache"))),
        Arc::new(|| Ok(true)),
    )
    .unwrap();
    let dir = root.join("app/php-8.4");
    fs::create_dir_all(&dir).unwrap();
    let cgi = dir.join("php-cgi.exe");
    let cli = dir.join("php.exe");
    let launcher = |path: &Path, banner: &str| {
        fs::write(
            path,
            format!("#!/bin/sh\ntest \"$*\" = '-n -v' && echo '{banner}'\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    launcher(&cgi, "PHP 8.4.1 (cgi-fcgi)");
    launcher(&cli, "PHP 8.4.1 (cli)");
    assert_eq!(module.discover().unwrap()[0].bin, cgi);
    assert!(module.known(&cgi).is_err());
    assert_eq!(module.known(&cli).unwrap(), ("8.4.1".into(), dir.clone()));
    launcher(&cli, "PHP 8.4.23 (cli)");
    assert!(module.known(&cli).is_err());
    module.discover().unwrap();
    assert!(module.known(&cli).is_err());
    assert!(!dir.join("php.ini").exists());
}
