use super::*;

#[test]
fn preserve_raw_path_and_keep_unresolved_rows() {
    let raw = r#";C:\bin; relative ;%HOME%;%BadKey%;$env:Path;\\server\share;C:\bin;;"#;
    let result = listing(raw.into(), |path| {
        if path == "%BadKey%" {
            return (String::new(), true);
        }
        (path.to_lowercase(), false)
    });
    assert_eq!(result.raw_path, raw);
    assert_eq!(
        result
            .list
            .iter()
            .map(|row| row.path.as_str())
            .collect::<Vec<_>>()
            .join(";"),
        raw
    );
    assert_eq!(result.list.iter().filter(|row| row.error).count(), 1);
    assert_eq!(result.list[2].raw, " relative ");
    assert_eq!(
        listing(String::new(), |_| (String::new(), false))
            .list
            .len(),
        1
    );
}

#[test]
fn expansion_does_not_evaluate_shell_syntax_or_recurse() {
    let names = |key: &str| match key {
        "home" => Some("空 间".to_string()),
        "inner" => Some("%HOME%".into()),
        _ => None,
    };
    assert_eq!(
        expand("%% %HoMe%/$env:HOME/%inner%/$env:unknown", names),
        "%% 空 间/空 间/%HOME%/$env:unknown"
    );
    assert_eq!(
        expand("$(whoami) & echo 'x' %APP-HOME% %absent%", names),
        "$(whoami) & echo 'x' %APP-HOME% %absent%"
    );
}

#[test]
fn save_sends_only_the_original_snapshot_and_never_replays_conflicts() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let count = Arc::new(AtomicU32::new(0));
    let calls = count.clone();
    let owner = WindowsEnvironment {
        commit: Some(Arc::new(move |paths, expected| {
            assert_eq!(calls.fetch_add(1, Ordering::Relaxed), 0);
            assert_eq!(expected, ";inherited ;a;");
            assert_eq!(paths, ["a", "", "inherited ", ""]);
            Err(Error::new("system_path_changed", "system_path_changed"))
        })),
    };
    let mut req = Update {
        paths: vec!["a".into(), "".into(), "inherited ".into(), "".into()],
        expected_path: ";inherited ;a;".into(),
    };
    req.paths.push("\0".into());
    assert_eq!(
        owner
            .update(Update {
                paths: req.paths.clone(),
                expected_path: req.expected_path.clone()
            })
            .unwrap_err()
            .code,
        "argument"
    );
    req.paths.pop();
    assert_eq!(owner.update(req).unwrap_err().code, "system_path_changed");
    assert_eq!(count.load(Ordering::Relaxed), 1);
    assert!(
        serde_json::from_str::<Update>(
            r#"{"paths":[],"expectedPath":"","otherVars":{"UNRELATED":"x"}}"#
        )
        .is_err()
    );
    assert!(serde_json::from_str::<Update>(r#"{"paths":[]}"#).is_err());
}
