use super::*;
use tempfile::tempdir;

#[test]
fn private_defaults_are_unique_and_existing_files_are_not_changed() -> Result<()> {
    let temp = tempdir()?;
    let path = prepare(temp.path())?;
    let original = read(&path)?;
    let first = original.parse::<Table>().unwrap();
    let second = defaults()?.parse::<Table>().unwrap();
    assert_eq!(first["bindAddr"].as_str(), Some("127.0.0.1"));
    assert_eq!(first["webServer"]["addr"].as_str(), Some("127.0.0.1"));
    for (section, key, length) in [("auth", "token", 48), ("webServer", "password", 36)] {
        let secret = first[section][key].as_str().unwrap();
        assert!(secret.len() == length && secret.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(second[section][key].as_str() != Some(secret));
    }
    assert_eq!(dashboard(temp.path())?, "http://127.0.0.1:7500/");
    assert!(read(&prepare(temp.path())?)? == original);
    Ok(())
}

#[test]
fn preflight_releases_probe_and_defers_native_templates() -> Result<()> {
    let _exclusive = flyenv_shared::lock(&crate::PORT_TEST)?;
    let temp = tempdir()?;
    let path = prepare(temp.path())?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let addr = listener.local_addr()?;
    write(
        &path,
        &format!("bindAddr='127.0.0.1'\nbindPort={}", addr.port()),
        false,
    )?;
    let error = preflight(temp.path()).unwrap_err();
    assert_eq!(error.code, "portInUse");
    assert!(error.message.contains("bindPort"));
    drop(listener);
    assert_eq!(preflight(temp.path())?, path);
    let _rebound = TcpListener::bind(addr)?;
    write(&path, "bindPort={{ .Envs.FRP_PORT }}", false)?;
    assert_eq!(preflight(temp.path())?, path);
    assert_eq!(dashboard(temp.path()).unwrap_err().code, "dashboardConfig");
    Ok(())
}

#[test]
fn dashboard_normalizes_without_credentials() -> Result<()> {
    for addr in ["", "0.0.0.0", "::"] {
        assert_eq!(
            dashboard_url(&format!("webServer.addr='{addr}'\nwebServer.port=80"))?,
            "http://127.0.0.1/"
        );
    }
    for port in ["0", "-1", "65536", "1.5", "'80'"] {
        assert_eq!(dashboard_url(&format!("webServer.port={port}"))?, "");
    }
    let content =
        "[webServer]\naddr='::1'\nport=7501\nuser='admin'\npassword='example'\ntls.certFile='a'\n";
    assert_eq!(dashboard_url(content)?, "http://[::1]:7501/");
    assert_eq!(
        dashboard_url(&format!("{content}tls.keyFile='b'"))?,
        "https://[::1]:7501/"
    );
    assert_eq!(
        dashboard_url("webServer.addr='user@localhost'\nwebServer.port=7500")
            .unwrap_err()
            .code,
        "dashboardAddress"
    );
    Ok(())
}
