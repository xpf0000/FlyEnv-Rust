use super::*;
use std::os::unix::fs::symlink;

fn query(id: &str, list: &SiteList) -> Registration {
    Registration {
        id: id.into(),
        revision: list.revision.clone(),
    }
}

fn watch(id: &str, list: &SiteList) -> Watch {
    Watch {
        site: Some(query(id, list)),
        known: None,
        catalog: None,
    }
}

fn isolated() -> Result<(tempfile::TempDir, Sites, SiteList)> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let mut list = sites.list()?;
    for port in [19086, 19087] {
        let draft = serde_json::from_value(json!({
            "name": "two.test", "root": root, "alias": "", "httpPort": port,
            "httpsPort": 0, "useSsl": false, "cert": "", "key": "", "phpBin": null
        }))
        .map_err(|e| Error::new("fixture", e))?;
        list = sites.save(&list.revision, None, draft)?;
    }
    Ok((dir, sites, list))
}

#[test]
fn recursive_templates_are_read_only_on_selection_and_never_redirected() {
    let (_temp, sites, _) = isolated().unwrap();
    let get = || {
        sites
            .rewrite_files(Watch {
                site: None,
                known: None,
                catalog: None,
            })
            .unwrap()
            .templates
            .unwrap()
    };
    assert!(get().is_empty());
    let folder = sites.application_root().join("NginxRewriteTemplate");
    let outside = sites.application_root().join("outside");
    fs::write(&outside, "outside").unwrap();
    let nested = folder.join("folder");
    fs::create_dir(&nested).unwrap();
    fs::write(folder.join("template"), "initial").unwrap();
    fs::write(nested.join("template.one.conf"), "nested").unwrap();
    symlink(&outside, folder.join("shortcut")).unwrap();
    symlink(&nested, folder.join("alias")).unwrap();
    fs::hard_link(&outside, folder.join("linked")).unwrap();
    let snapshot = get();
    assert_eq!(
        snapshot
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["folder/template.one.conf", "template"]
    );
    let read = |path: &str| sites.read_rewrite_template(Selection { path: path.into() });
    for path in [
        "../outside",
        "shortcut",
        "alias/template.one.conf",
        "linked",
        outside.to_str().unwrap(),
    ] {
        assert!(read(path).is_err(), "{path}");
    }
    assert_eq!(read("folder/template.one.conf").unwrap(), "nested");
    fs::write(folder.join("template"), "replaced text").unwrap();
    fs::remove_file(nested.join("template.one.conf")).unwrap();
    let changed = get();
    assert_eq!(changed.len(), 1);
    assert_ne!(snapshot[1].stamp, changed[0].stamp);
    assert_eq!(read("template").unwrap(), "replaced text");
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
}

#[test]
fn only_explicit_open_creates_a_managed_file_and_rename_keeps_its_id() {
    let (_temp, sites, list) = isolated().unwrap();
    let site = &list.items[0];
    let sibling = &list.items[1];
    let key = &site.id;
    let legacy = sites.application_root().join("vhost/rewrite");
    fs::create_dir_all(&legacy).unwrap();
    fs::write(legacy.join("two.test.conf"), "ambiguous").unwrap();
    let managed = sites.directory.path.join(managed(key).unwrap());
    assert!(
        sites
            .rewrite_files(watch(key, &list))
            .unwrap()
            .content
            .is_none()
    );
    assert!(!managed.exists());
    assert_eq!(sites.open_rewrite(&query(key, &list)).unwrap(), managed);
    let first = sites.rewrite_files(watch(key, &list)).unwrap();
    assert_eq!(first.content.as_deref(), Some(""));
    let mut again = watch(key, &list);
    again.known = Some(first.stamp);
    assert!(sites.rewrite_files(again).unwrap().content.is_none());
    let mut next = site.draft.clone();
    next.name = "changed.test".into();
    let rule = "location / {\n    try_files $uri $uri/ /index.php?$args;\n}";
    next.nginx_rewrite = Some(rule.to_owned());
    let after = sites.save(&list.revision, Some(key), next.clone()).unwrap();
    assert!(sites.open_rewrite(&query(key, &list)).is_err());
    assert_eq!(sites.open_rewrite(&query(key, &after)).unwrap(), managed);
    assert_eq!(fs::read_to_string(&managed).unwrap(), rule);
    assert_eq!(
        sites
            .rewrite_files(watch(&sibling.id, &after))
            .unwrap()
            .content
            .as_deref(),
        Some("ambiguous")
    );
    let sibling_path = legacy.join(format!("{}.conf", sibling.id));
    fs::write(&sibling_path, "by id").unwrap();
    assert_eq!(
        sites.open_rewrite(&query(&sibling.id, &after)).unwrap(),
        sibling_path
    );
    fs::write(&managed, "edited outside").unwrap();
    assert_eq!(
        sites
            .rewrite_files(watch(key, &after))
            .unwrap()
            .content
            .as_deref(),
        Some("edited outside")
    );
    next.nginx_rewrite = Some(String::new());
    let final_list = sites.save(&after.revision, Some(key), next).unwrap();
    assert_eq!(fs::read_to_string(&managed).unwrap(), "edited outside");
    sites.remove(&final_list.revision, key).unwrap();
    assert_eq!(fs::read_to_string(&managed).unwrap(), "edited outside");
    assert_eq!(fs::read_to_string(&sibling_path).unwrap(), "by id");
}

#[test]
fn a_redirected_rewrite_cannot_replace_an_unrelated_file() {
    let (_temp, sites, list) = isolated().unwrap();
    let key = &list.items[0].id;
    let managed = sites.open_rewrite(&query(key, &list)).unwrap();
    let other = sites
        .open_rewrite(&query(&list.items[1].id, &list))
        .unwrap();
    fs::remove_file(&managed).unwrap();
    symlink(&other, &managed).unwrap();
    assert!(sites.open_rewrite(&query(key, &list)).is_err());
    assert!(sites.rewrite_files(watch(key, &list)).is_err());
    assert!(
        sites
            .remove(&list.revision, key)
            .unwrap()
            .apply_error
            .is_some()
    );
    assert!(other.exists());
    sites
        .remove(&sites.list().unwrap().revision, &list.items[1].id)
        .unwrap();
    assert!(!other.exists());
}

#[test]
fn even_another_valid_rule_is_not_discarded_on_remove() {
    let (_temp, sites, list) = isolated().unwrap();
    let key = &list.items[0].id;
    let path = sites.open_rewrite(&query(key, &list)).unwrap();
    let external = "location / {\n    try_files $uri $uri/ /index.php?$args;\n}";
    assert!(crate::nginx::preset(external).is_some());
    fs::write(&path, external).unwrap();
    sites.remove(&list.revision, key).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), external);
}

#[test]
fn saved_selection_supersedes_the_seen_file_but_not_a_later_edit() {
    let (_temp, sites, list) = isolated().unwrap();
    let site = &list.items[0];
    let key = &site.id;
    let legacy = sites.application_root().join("vhost/rewrite");
    fs::create_dir_all(&legacy).unwrap();
    let source = legacy.join(format!("{key}.conf"));
    fs::write(&source, "external").unwrap();
    let seen = sites.rewrite_files(watch(key, &list)).unwrap();
    assert_eq!(seen.content.as_deref(), Some("external"));
    let mut draft = site.draft.clone();
    let rule = "location / {\n    try_files $uri $uri/ /index.php?$args;\n}";
    draft.nginx_rewrite = Some(rule.into());
    let saved = sites
        .save_from_editor(
            &list.revision,
            Some(key),
            draft.clone(),
            || Ok(false),
            false,
            Some(&seen.stamp),
        )
        .unwrap();
    assert_eq!(fs::read_to_string(&source).unwrap(), "external");
    let reopen = sites.rewrite_files(watch(key, &saved)).unwrap();
    assert_eq!(reopen.stamp, seen.stamp);
    assert_eq!(reopen.content, None);
    assert_eq!(saved.items[0].draft.nginx_rewrite.as_deref(), Some(rule));
    fs::write(&source, "external again").unwrap();
    let mut ongoing = watch(key, &saved);
    ongoing.known = Some(reopen.stamp);
    assert_eq!(
        sites.rewrite_files(ongoing).unwrap().content.as_deref(),
        Some("external again")
    );
    draft.nginx_rewrite = Some(String::new());
    let stale = sites
        .save_from_editor(
            &saved.revision,
            Some(key),
            draft,
            || Ok(false),
            false,
            Some(&seen.stamp),
        )
        .unwrap();
    assert_eq!(
        sites
            .rewrite_files(watch(key, &stale))
            .unwrap()
            .content
            .as_deref(),
        Some("external again")
    );
}

#[test]
fn registered_id_and_old_hostname_collisions_isolate_both_directions() {
    let (_temp, sites, _) = isolated().unwrap();
    let legacy = sites.application_root().join("vhost/rewrite");
    fs::create_dir_all(&legacy).unwrap();
    let path = sites.directory.path.join("host.json");
    let mut rows = sites.read_for_preview().unwrap().rows;
    rows[0]["id"] = json!(101);
    rows[0]["name"] = json!("Second");
    rows[1]["id"] = json!("second");
    rows[1]["name"] = json!("101");
    fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let list = sites.list().unwrap();
    for key in ["101", "second"] {
        fs::write(legacy.join(format!("{key}.conf")), "ambiguous").unwrap();
        assert!(sites.unregistered_rewrite(key).is_err());
    }
    for key in ["101", "second"] {
        assert_eq!(
            sites.rewrite_files(watch(key, &list)).unwrap().content,
            None
        );
        let file = sites.open_rewrite(&query(key, &list)).unwrap();
        assert_eq!(file, sites.directory.path.join(managed(key).unwrap()));
        assert_eq!(fs::read_to_string(file).unwrap(), "");
    }
    rows[0]["id"] = json!("SECOND");
    fs::write(path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let list = sites.list().unwrap();
    assert!(sites.open_rewrite(&query("second", &list)).is_err());
    assert_eq!(
        sites.rewrite_files(watch("SECOND", &list)).unwrap().content,
        None
    );
}

#[test]
fn idle_polls_skip_registry_catalog_and_payloads_then_revalidate_changes() {
    let (_temp, sites, list) = isolated().unwrap();
    let key = &list.items[0].id;
    let folder = template_root(&sites).unwrap();
    let nested = folder.join("nested");
    fs::create_dir(&nested).unwrap();
    for i in 0..192 {
        fs::write(nested.join(format!("{i:03}")), "old").unwrap();
    }
    let first = sites.rewrite_files(watch(key, &list)).unwrap();
    assert_eq!(first.templates.unwrap().len(), 192);
    let poll = || {
        let mut req = watch(key, &list);
        req.known = Some(first.stamp.clone());
        req.catalog = Some(first.catalog.clone());
        sites.rewrite_files(req).unwrap()
    };
    for _ in 0..60 {
        let same = poll();
        assert!(same.templates.is_none() && same.content.is_none());
    }
    {
        let cache = lock(&sites.rewrite_cache).unwrap();
        assert_eq!((cache.preview_reads, cache.scans), (1, 1));
    }
    fs::write(nested.join("191"), "edited in place").unwrap();
    let changed = poll().templates.or_else(|| poll().templates).unwrap();
    assert_eq!(changed.len(), 192);
    let legacy = sites.application_root().join("vhost/rewrite");
    fs::create_dir_all(&legacy).unwrap();
    fs::write(legacy.join(format!("{key}.conf")), "new file").unwrap();
    assert_eq!(poll().content.as_deref(), Some("new file"));
    let mut old = watch(key, &list);
    old.known = Some(poll().stamp);
    sites.remove(&list.revision, key).unwrap();
    let stale = sites.rewrite_files(old).unwrap();
    assert_eq!(stale.stamp, "");
    assert!(stale.content.is_none());
}

#[test]
fn noneditable_and_expired_registrations_do_not_reparse_the_registry() {
    let (_temp, sites, list) = isolated().unwrap();
    let key = &list.items[0].id;
    let doc = sites.read_for_preview().unwrap();
    let initial = fs::read(&doc.path).unwrap();
    let mut old = doc.rows;
    old[0]["nginx"]["rewrite"] = json!("unrecognized legacy rule");
    fs::write(&doc.path, serde_json::to_vec(&old).unwrap()).unwrap();
    let custom = sites.list().unwrap();
    let file = sites
        .application_root()
        .join("vhost/rewrite")
        .join(format!("{key}.conf"));
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "current").unwrap();
    for (n, current) in [&list, &custom].into_iter().enumerate() {
        let mut known = None;
        for _ in 0..60 {
            let mut poll = watch(key, current);
            poll.known = known.take();
            let reply = sites.rewrite_files(poll).unwrap();
            assert!(reply.content.is_none());
            assert!(reply.stamp.is_empty());
            known = Some(reply.stamp);
        }
        assert_eq!(lock(&sites.rewrite_cache).unwrap().preview_reads, n + 1);
    }
    fs::write(&doc.path, initial).unwrap();
    let mut restored = watch(key, &list);
    restored.known = Some(String::new());
    assert_eq!(
        sites.rewrite_files(restored).unwrap().content.as_deref(),
        Some("current")
    );
}

#[test]
fn conflicting_id_does_not_replace_or_remove_managed_files() {
    let (_temp, sites, _) = isolated().unwrap();
    let mut doc = sites.read_for_preview().unwrap();
    doc.rows[0]["id"] = json!("second");
    doc.rows[1]["id"] = json!("SECOND");
    fs::write(&doc.path, serde_json::to_vec(&doc.rows).unwrap()).unwrap();
    let list = sites.list().unwrap();
    let managed = sites.directory.path.join(managed("second").unwrap());
    fs::create_dir_all(managed.parent().unwrap()).unwrap();
    fs::write(&managed, "").unwrap();
    let mut draft = list.items[0].draft.clone();
    draft.nginx_rewrite =
        Some("location / {\n    try_files $uri $uri/ /index.php?$args;\n}".into());
    let after = sites.save(&list.revision, Some("second"), draft).unwrap();
    assert_eq!(fs::read_to_string(&managed).unwrap(), "");
    // On a case-sensitive volume exercise the same spelling as well.
    let peer = managed.with_file_name("SECOND.conf");
    fs::write(&peer, "").unwrap();
    sites.remove(&after.revision, "SECOND").unwrap();
    assert_eq!(fs::read_to_string(&peer).unwrap(), "");
    assert_eq!(fs::read_to_string(&managed).unwrap(), "");
}
