//! The caller owns the per-installation lock and proves that the JVM is stopped.
//! Keep the previous YAML if signing or final revision verification fails.
mod issuer;
#[cfg(test)]
mod tests;
mod yaml;

use flyenv_core::files;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LocalTlsResult {
    pub directory: PathBuf,
    pub backup: PathBuf,
    pub ca_cert: PathBuf,
}

fn exclusive(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.set_permissions(fs::Permissions::from_mode(mode))?;
    file.sync_all()?;
    Ok(())
}

fn identity(dir: &Path) -> Result<String> {
    if dir.canonicalize()? != dir || !dir.is_dir() {
        return Err(Error::new("ownership", "OpenSearch TLS directory changed"));
    }
    files::file_id(&dir.metadata()?)
}

fn verify(dir: &Path, expected: &str) -> Result<()> {
    if identity(dir)? != expected {
        return Err(Error::new("ownership", "OpenSearch TLS directory replaced"));
    }
    Ok(())
}

fn verify_contents(path: &Path, root: &Path, expected: &[u8]) -> Result<()> {
    files::checked_private_file(path, root)?;
    let input = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let mut current = Vec::new();
    input
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut current)?;
    if current != expected {
        return Err(Error::new(
            "conflict",
            "OpenSearch TLS files changed before publication",
        ));
    }
    Ok(())
}

pub(super) fn configure(
    config_dir: &Path,
    ca_cert: &Path,
    ca_key: &Path,
    recheck: impl Fn() -> Result<()>,
) -> Result<LocalTlsResult> {
    recheck()?;
    let config = config_dir.canonicalize()?;
    let parent_id = identity(&config)?;
    let file = files::checked_private_file(&config.join("opensearch.yml"), &config)?;
    let original = files::read_config(&file, &config)?;
    let input = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&file)?;
    let meta = input.metadata()?;
    let id = files::file_id(&meta)?;
    let mut bytes = Vec::new();
    input.take(8 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
    if format!("{:x}", Sha256::digest(&bytes)) != original.revision {
        return Err(Error::new("conflict", "OpenSearch configuration changed"));
    }
    let pairs = issuer::issue(ca_cert, ca_key)?;
    let generation = Uuid::new_v4().to_string();
    let folder = format!("flyenv-tls/{generation}");
    let updated = yaml::update(&original.text, &folder, &pairs.node_dn, &pairs.admin_dn)?;
    let backup = config.join(format!("opensearch.yml.flyenv-{}.bak", Uuid::new_v4()));
    let parent = config.join("flyenv-tls");
    let directory = parent.join(&generation);
    check_active()?;
    verify(&config, &parent_id)?;
    if !parent.try_exists()? {
        fs::DirBuilder::new().mode(0o700).create(&parent)?;
    }
    let tls_id = identity(&parent)?;
    fs::DirBuilder::new().mode(0o700).create(&directory)?;
    let dir_id = identity(&directory)?;
    let mut created = Vec::new();
    let result = (|| -> Result<()> {
        for (name, data) in [
            ("root-ca.pem", &pairs.root),
            ("node.pem", &pairs.node.chain),
            ("node-key.pem", &pairs.node.key),
            ("admin.pem", &pairs.admin.chain),
            ("admin-key.pem", &pairs.admin.key),
        ] {
            verify(&directory, &dir_id)?;
            let path = directory.join(name);
            let mut output = File::options()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)?;
            created.push((path, files::file_id(&output.metadata()?)?, data));
            output.write_all(data)?;
            output.sync_all()?;
        }
        verify(&config, &parent_id)?;
        exclusive(&backup, &bytes, meta.permissions().mode() & 0o777)?;
        recheck()?;
        check_active()?;
        verify(&config, &parent_id)?;
        verify(&parent, &tls_id)?;
        verify(&directory, &dir_id)?;
        verify_contents(&backup, &config, &bytes)?;
        for (path, expected, contents) in &created {
            verify_contents(path, &directory, contents)?;
            if files::file_id(&path.metadata()?)? != *expected {
                return Err(Error::new("conflict", "OpenSearch certificate changed"));
            }
        }
        files::save_private_config_bound(&file, &config, &updated, &original.revision, &id)?;
        Ok(())
    })();
    if let Err(error) = result {
        let cleanup = (|| -> Result<()> {
            verify(&directory, &dir_id)?;
            for (path, expected, _) in created {
                if path.try_exists()? && files::file_id(&path.symlink_metadata()?)? == expected {
                    fs::remove_file(path)?;
                }
            }
            fs::remove_dir(&directory)?;
            Ok(())
        })();
        if let Err(failure) = cleanup {
            return Err(Error::new(
                "tlsCleanup",
                format!("{error}\nTLS cleanup failed: {failure}"),
            ));
        }
        return Err(error);
    }
    Ok(LocalTlsResult {
        directory,
        backup,
        ca_cert: ca_cert.into(),
    })
}
