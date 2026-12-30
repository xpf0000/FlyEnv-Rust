use super::*;

fn setup() -> (tempfile::TempDir, AliasRequest, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let bin = root.join("demo 5% & 6!.phar");
    fs::write(&bin, "test").unwrap();
    let request = AliasRequest {
        module: "composer".into(),
        bin,
        id: None,
        name: Some("composer2".into()),
        interpreter: None,
        revision: String::new(),
        confirmed: true,
    };
    (temp, request, root)
}

fn interpreter(root: &Path, name: &str) -> Interpreter {
    let bin = root.join(name);
    fs::write(&bin, "test").unwrap();
    Interpreter {
        bin,
        version: "8.4.0".into(),
    }
}

#[test]
fn prepared_command_is_inert_and_identical_on_explicit_retry_after_cancel() {
    let (_temp, mut request, root) = setup();
    let index = root.join("metadata");
    let a = interpreter(&root, "php.exe");
    let b = interpreter(&root, "php2.exe");
    let prepare = |request: &AliasRequest, command: &Interpreter| {
        Change::prepare(
            &root,
            load(&index).unwrap(),
            request,
            command.bin.clone(),
            Some(command.clone()),
        )
        .unwrap()
    };
    let plan = prepare(&request, &a);
    assert!(load(&index).unwrap().is_empty());
    let list = plan.finish(&root, &index).unwrap();
    let row = list[0].display(&root);
    let script = fs::read_to_string(&row.path).unwrap();
    assert!(script.ends_with("demo 5%% & 6!.phar\" %*"));
    assert!(script.contains("php.exe\" \""));
    assert_eq!(list[0].reveal(&root, true).unwrap(), a.bin);
    assert_eq!(list[0].reveal(&root, false).unwrap(), row.path);
    request.id = Some(row.id.clone());
    drop(prepare(&request, &b));
    assert!(load(&index).unwrap()[0].reveal(&root, true).is_err());
    let changed = prepare(&request, &b).finish(&root, &index).unwrap();
    assert_eq!(changed[0].id, row.id);
    assert_eq!(changed[0].reveal(&root, true).unwrap(), b.bin);
    request.name = None;
    let delete = Change::prepare(&root, changed, &request, request.bin.clone(), None).unwrap();
    assert!(!row.path.exists());
    assert!(delete.finish(&root, &index).unwrap().is_empty());
}

#[test]
fn never_publish_or_remove_an_externally_replaced_batch_file() {
    let (_temp, mut request, root) = setup();
    let index = root.join("metadata");
    let bin = request.bin.clone();
    let plan = Change::prepare(&root, vec![], &request, bin.clone(), None).unwrap();
    let list = plan.finish(&root, &index).unwrap();
    let path = list[0].file(&root);
    request.id = Some(list[0].id.clone());
    let edit = Change::prepare(&root, list.clone(), &request, bin.clone(), None).unwrap();
    fs::write(&path, "manual").unwrap();
    assert!(edit.finish(&root, &index).is_err());
    assert!(Change::prepare(&root, list.clone(), &request, bin.clone(), None).is_err());
    request.name = None;
    assert!(Change::prepare(&root, list, &request, bin, None).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"manual");
}

#[test]
fn invalid_and_duplicate_names_never_prepare_files() {
    let (_temp, mut request, root) = setup();
    for name in [
        "../outside",
        "../a",
        "NUL",
        "Lpt2.txt",
        "bad&cmd",
        "a.",
        " -a ",
        "demo:alt",
    ] {
        request.name = Some(name.into());
        assert!(Change::prepare(&root, vec![], &request, request.bin.clone(), None).is_err());
    }
    assert_eq!(fs::read_dir(root.join("alias")).unwrap().count(), 0);
    request.name = Some("demo".into());
    let plan = Change::prepare(&root, vec![], &request, request.bin.clone(), None).unwrap();
    request.name = Some("DEMO".into());
    assert!(Change::prepare(&root, plan.records, &request, request.bin.clone(), None).is_err());
}

#[cfg(unix)]
#[test]
fn cannot_redirect_alias_preparation_through_a_symlink() {
    let (_temp, request, root) = setup();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("alias")).unwrap();
    assert!(Change::prepare(&root, vec![], &request, request.bin.clone(), None).is_err());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}
