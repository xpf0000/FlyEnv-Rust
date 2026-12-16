use super::*;

#[test]
fn service_probe_compatibility() -> Result<()> {
    for probe in ["RPC", "Connectivity"] {
        let state = gateway::parse(&format!(
            "Service: Scheduled Task (registered)\nDashboard: http://127.0.0.1:18789/\n{probe} probe: ok\nConnected (no operator scope)"
        ))?;
        assert!(state.installed && state.running && !state.stopped);
        assert_eq!(state.dashboard, "http://127.0.0.1:18789/");
        assert!(gateway::parse(&format!("{probe} probe: failed"))?.stopped);
    }
    assert!(gateway::parse("").is_err());
    assert!(!gateway::parse("Service: Scheduled Task (missing)")?.installed);
    assert!(gateway::parse("Service: Scheduled Task (missing)\nRPC probe: ok")?.installed);
    for bad in [
        "file:///tmp/example",
        "https://u:p@localhost/",
        "data:text/plain,example",
        "not a URL",
    ] {
        assert!(
            gateway::parse(&format!("Dashboard: {bad}"))?
                .dashboard
                .is_empty()
        );
    }
    Ok(())
}

#[test]
fn commands_preserve_input_and_update_behavior() -> Result<()> {
    let rows = crate::gateway_task::items(tasks::TASKS.data)?;
    assert_eq!(rows.len(), 119);
    assert_eq!(rows.iter().filter(|c| c.need_input).count(), 43);
    assert_eq!(rows.iter().filter(|c| c.need_refresh).count(), 6);
    assert!(
        rows.iter()
            .all(|c| c.label.starts_with("openclaw ") && !c.label.chars().any(char::is_control))
    );
    assert!(
        rows.iter()
            .any(|c| c.label == "openclaw update" && c.need_refresh && !c.need_input)
    );
    Ok(())
}
