use super::*;
use flyenv_platform::command::isolated_output;
use std::{cell::Cell, process::Command, time::Duration};
use x509_cert::Certificate;

fn openssl(root: &Path, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("/usr/bin/openssl");
    cmd.current_dir(root)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .args(args);
    let result = isolated_output(&mut cmd, Duration::from_secs(15), check_active)?;
    assert!(
        result.status.success(),
        "{} failed in isolated test",
        args[0]
    );
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

fn ca(root: &Path, usage: &str) -> Result<(PathBuf, PathBuf)> {
    let config = format!(
        "[req]\ndistinguished_name=dn\nprompt=no\nx509_extensions=ca\n[dn]\nCN=FlyEnv OpenSearch test CA\n[ca]\nbasicConstraints=critical,CA:TRUE\nkeyUsage=critical,{usage}\n"
    );
    fs::write(root.join("test.conf"), config)?;
    openssl(
        root,
        &[
            "req",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-sha256",
            "-x509",
            "-days",
            "2",
            "-config",
            "test.conf",
            "-keyout",
            "CA key.pem",
            "-out",
            "CA.pem",
        ],
    )?;
    Ok((root.join("CA.pem"), root.join("CA key.pem")))
}

#[test]
fn distinct_signed_node_and_admin_and_private_atomic_config() -> Result<()> {
    let temp = tempfile::Builder::new()
        .prefix("OpenSearch TLS ")
        .tempdir()?;
    let root = temp.path().canonicalize()?;
    let (crt, key) = ca(&root, "keyCertSign")?;
    let ca_bytes = fs::read(&crt)?;
    let key_bytes = fs::read(&key)?;
    let config = root.join("config");
    fs::create_dir(&config)?;
    let file = config.join("opensearch.yml");
    let original = b"cluster.name: example\nplugins.security.disabled: true\n";
    fs::write(&file, original)?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640))?;
    let result = configure(&config, &crt, &key, || Ok(()))?;
    let dir = &result.directory;
    assert_eq!(fs::read(&result.backup)?, original);
    assert_eq!(result.ca_cert, crt);
    let names = fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<std::io::Result<Vec<_>>>()?;
    assert_eq!(names.len(), 5);
    for name in &names {
        assert_eq!(
            dir.join(name).metadata()?.permissions().mode() & 0o777,
            0o600
        );
    }
    assert_eq!(dir.metadata()?.permissions().mode() & 0o777, 0o700);
    assert_eq!(file.metadata()?.permissions().mode() & 0o777, 0o640);
    assert_eq!(
        result.backup.metadata()?.permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(fs::read(dir.join("root-ca.pem"))?, ca_bytes);
    assert_eq!(fs::read(&key)?, key_bytes);
    assert_eq!(fs::read(&crt)?, ca_bytes);
    let updated = fs::read_to_string(&file)?;
    let authorities = Certificate::load_pem_chain(&ca_bytes).unwrap();
    let expiration = authorities[0]
        .tbs_certificate()
        .validity()
        .not_after
        .to_unix_duration();
    for role in ["node", "admin"] {
        let cert = format!("{role}.pem");
        let pair = fs::read_to_string(dir.join(format!("{role}-key.pem")))?;
        assert!(pair.starts_with("-----BEGIN PRIVATE KEY-----"));
        openssl(dir, &["verify", "-CAfile", "root-ca.pem", &cert])?;
        let body = openssl(dir, &["x509", "-noout", "-text", "-in", &cert])?;
        let certificates = Certificate::load_pem_chain(&fs::read(dir.join(&cert))?).unwrap();
        let leaf = certificates[0].tbs_certificate();
        assert!(updated.contains(&leaf.subject().to_string()));
        assert!(leaf.validity().not_after.to_unix_duration() <= expiration);
        assert!(body.contains("Client Authentication"));
        assert_eq!(body.contains("Server Authentication"), role == "node");
        if role == "node" {
            assert!(
                body.contains("DNS:localhost")
                    && body.contains("127.0.0.1")
                    && body.contains("IP Address:0:0:0:0:0:0:0:1")
            );
        }
    }
    assert_ne!(
        fs::read(dir.join("node-key.pem"))?,
        fs::read(dir.join("admin-key.pem"))?
    );
    assert!(configure(&config, &crt, &dir.join("node-key.pem"), || Ok(())).is_err());
    assert!(
        configure(
            &config,
            &dir.join("node.pem"),
            &dir.join("node-key.pem"),
            || Ok(())
        )
        .is_err()
    );
    assert_eq!(fs::read_to_string(&file)?, updated);
    Ok(())
}

#[test]
fn failed_recheck_preserves_original_backup_and_removes_only_new_generation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let (crt, key) = ca(&root, "keyCertSign")?;
    let file = root.join("opensearch.yml");
    fs::write(&file, "cluster.name: initial\n")?;
    let prior = root.join("flyenv-tls/old");
    fs::create_dir_all(&prior)?;
    let calls = Cell::new(0);
    let changed = configure(&root, &crt, &key, || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            fs::write(&file, "cluster.name: manual\n")?;
        }
        Ok(())
    });
    assert!(matches!(changed,Err(error) if error.code=="conflict"));
    assert_eq!(fs::read_to_string(&file)?, "cluster.name: manual\n");
    assert!(prior.is_dir());
    assert_eq!(fs::read_dir(root.join("flyenv-tls"))?.count(), 1);
    let mut backups = fs::read_dir(&root)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "bak"));
    assert_eq!(
        fs::read_to_string(backups.next().unwrap())?,
        "cluster.name: initial\n"
    );
    assert!(backups.next().is_none());
    let result = configure(&root, &crt, &key, || Ok(()))?;
    assert_eq!(fs::read_to_string(result.backup)?, "cluster.name: manual\n");
    Ok(())
}

#[test]
fn stopped_check_and_signing_usage_are_required_before_publication() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let (crt, key) = ca(&root, "digitalSignature")?;
    let file = root.join("opensearch.yml");
    fs::write(&file, "")?;
    let busy = configure(&root, &crt, &key, || Err(Error::new("busy", "running")));
    assert!(matches!(busy,Err(error) if error.code=="busy"));
    let invalid = configure(&root, &crt, &key, || Ok(()));
    assert!(matches!(invalid,Err(error) if error.code=="tlsCAInvalid"));
    assert!(!root.join("flyenv-tls").exists());
    assert!(fs::read(&file)?.is_empty());
    Ok(())
}

#[test]
fn validity_bounds_reject_expired_or_not_yet_valid_authorities() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let (crt, _) = ca(&temp.path().canonicalize()?, "keyCertSign")?;
    let bytes = fs::read(crt)?;
    let chain = Certificate::load_pem_chain(&bytes).unwrap();
    let window = chain[0].tbs_certificate().validity();
    let from = window.not_before.to_unix_duration();
    let end = window.not_after.to_unix_duration();
    assert!(issuer::deadline(&bytes, from - Duration::from_secs(1)).is_err());
    assert!(issuer::deadline(&bytes, end).is_err());
    assert_eq!(issuer::deadline(&bytes, from)?, end);
    Ok(())
}

#[test]
fn refuses_changed_output_and_reports_cleanup_failure_without_erasing_foreign_files() -> Result<()>
{
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let (crt, key) = ca(&root, "keyCertSign")?;
    let file = root.join("opensearch.yml");
    fs::write(&file, "cluster.name: unchanged\n")?;
    let parent = root.join("flyenv-tls");
    let result = configure(&root, &crt, &key, || {
        if parent.try_exists()? {
            let dir = fs::read_dir(&parent)?.next().unwrap()?.path();
            fs::write(dir.join("node.pem"), "changed")?;
            fs::write(dir.join("unrelated"), "keep")?;
        }
        Ok(())
    });
    assert!(matches!(result,Err(e) if e.code=="tlsCleanup" && e.message.contains("conflict")));
    let dir = fs::read_dir(&parent)?.next().unwrap()?.path();
    assert_eq!(fs::read_to_string(dir.join("unrelated"))?, "keep");
    assert_eq!(fs::read_dir(dir)?.count(), 1);
    assert_eq!(fs::read_to_string(file)?, "cluster.name: unchanged\n");
    Ok(())
}

#[test]
fn distinguishes_missing_and_unmatched_ca_files() -> Result<()> {
    let first = tempfile::tempdir()?;
    let second = tempfile::tempdir()?;
    let (crt, _) = ca(&first.path().canonicalize()?, "keyCertSign")?;
    assert!(
        matches!(issuer::issue(&crt, &first.path().join("absent")), Err(e) if e.code=="tlsCAMissing")
    );
    let (_, key) = ca(&second.path().canonicalize()?, "keyCertSign")?;
    assert!(matches!(issuer::issue(&crt, &key), Err(e) if e.code=="tlsCAInvalid"));
    Ok(())
}
