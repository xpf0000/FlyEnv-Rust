use super::*;

#[test]
fn commands_and_input_match_the_pinned_catalog() -> Result<()> {
    let items = tasks::items()?;
    assert_eq!(items.len(), 84);
    assert_eq!(items.iter().filter(|c| c.need_input).count(), 23);
    assert_eq!(items.iter().filter(|c| c.need_refresh).count(), 5);
    assert!(items.iter().any(|c| c.label == "hermes --tui"));
    assert!(
        items
            .iter()
            .all(|c| c.label.starts_with("hermes ") && !c.label.chars().any(char::is_control))
    );
    Ok(())
}
#[test]
fn status_needs_both_service_line_and_pid() {
    assert!(!gateway::parse("PID: 888\n").running);
    assert!(!gateway::parse("Gateway service is loaded").running);
    assert!(gateway::parse("User gateway service is stopped").installed);
    assert!(gateway::parse("Gateway service is loaded\n\"PID\" = 123;").running);
    assert!(gateway::parse("User gateway service is running\nPID: 991").running);
}

#[test]
fn sessions_keep_preview_columns_and_trailing_identity() {
    assert!(parse_sessions("No sessions found").is_empty());
    let rows = parse_sessions(
        "Preview   Last Active   Source   ID\n─────\nFirst   second   2 days ago   cli   a-b-c\nshort",
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "First second");
    assert_eq!(rows[0].id, "a-b-c");
}

#[test]
fn skill_switch_roundtrip_preserves_unrelated_keys() -> Result<()> {
    use skills::disabled::patch;
    for src in [
        "",
        "skills:\n  other: true\n",
        "skills:\n  disabled: [x, x]\n",
        "skills:\n  disabled:\n    - x\n",
    ] {
        let text = format!("# before\nother:\n  disabled: [other]\n{src}after: 1\n");
        let next = patch(&text, "a: # b", true)?;
        assert!(next.contains("# before\nother:\n  disabled: [other]"));
        assert!(next.contains("after: 1"));
        assert!(next.contains("\"a: # b\""));
        let enabled = patch(&next, "a: # b", false)?;
        assert!(!enabled.contains("a: # b"));
        assert!(patch(&enabled, "x", false)?.contains("disabled: []"));
    }
    assert!(patch("skills: malformed", "foo", true).is_err());
    Ok(())
}
