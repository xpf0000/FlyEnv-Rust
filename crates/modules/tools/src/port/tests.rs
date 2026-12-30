use super::*;

fn row(pid: u32, ppid: u32, time: &str) -> Row {
    Row {
        pid,
        ppid,
        created: time.into(),
        user: "fixture".into(),
        command: "example --parent 42".into(),
    }
}

#[test]
fn strict_port_and_exact_pid_tree_skip_reused_parents_and_cycles() {
    for bad in [
        "", "-1", "0", "00000", "123456", "65536", "8a", " 80", "80 ", "+1", "1.5",
    ] {
        assert!(port_number(bad).is_err(), "{bad}");
    }
    assert_eq!(port_number("00001").unwrap(), 1);
    assert_eq!(port_number("65535").unwrap(), 65535);
    let rows = vec![
        row(142, 1, "1"),
        row(42, 9, "2"),
        row(33, 42, "1"),
        row(32, 42, "3"),
        row(4, 32, "4"),
        row(12, 42, "2"),
        row(9, 12, "2"),
    ];
    let tree = process_tree(&[42, 32, 42, 777], &rows);
    assert_eq!(
        tree.iter().map(|r| r.pid).collect::<Vec<_>>(),
        [42, 32, 4, 12, 9]
    );
}

#[test]
fn selection_must_belong_to_the_confirmed_query() {
    let ports = Ports::default();
    let id = ports
        .publish(vec![row(42, 1, "1"), row(32, 42, "1")])
        .unwrap()
        .id;
    let mut request = Stop {
        id,
        confirmed: false,
        pids: vec![32, 42, 32],
    };
    assert!(ports.targets(&request).is_err());
    request.confirmed = true;
    assert_eq!(ports.targets(&request).unwrap(), vec![32, 42]);
    request.pids.push(99999);
    assert!(ports.targets(&request).is_err());
    request.pids.clear();
    assert!(ports.targets(&request).is_err());
    request.pids.push(42);
    ports.publish(vec![]).unwrap();
    assert!(ports.targets(&request).is_err());
}

#[cfg(unix)]
#[test]
fn ordinary_stop_signals_only_the_owned_fixture_and_reaps_it() {
    use std::os::unix::process::ExitStatusExt;
    let mut child = std::process::Command::new("/bin/sleep")
        .arg("15")
        .spawn()
        .unwrap();
    let ports = Ports::default();
    let id = ports
        .publish(vec![row(child.id(), std::process::id(), "1")])
        .unwrap()
        .id;
    assert!(
        ports
            .stop(Stop {
                id,
                confirmed: true,
                pids: vec![child.id(), child.id()]
            })
            .unwrap()
    );
    assert_eq!(child.wait().unwrap().signal(), Some(9));
}

#[test]
fn history_is_deduplicated_newest_first_and_independent_of_favorites() {
    let root = tempfile::tempdir().unwrap();
    let read = |tools: &Tools, value: Option<String>| tools.history(History { value }).unwrap();
    let tools = Tools::new(root.path()).unwrap();
    let before = tools.read(&tools.file().unwrap()).unwrap().0;
    assert!(read(&tools, None).is_empty());
    for i in 1..=12 {
        read(&tools, Some(i.to_string()));
    }
    let history = read(&tools, Some("7".into()));
    assert_eq!(
        history,
        ["7", "12", "11", "10", "9", "8", "6", "5", "4", "3"]
    );
    assert_eq!(tools.read(&tools.file().unwrap()).unwrap().0, before);
    drop(tools);
    assert_eq!(read(&Tools::new(root.path()).unwrap(), None), history);
}
