use super::*;

fn library(name: &str) -> Value {
    json!({"name":name,"full_name":name,"tap":"homebrew/core","installed":[{"version":"1"}],"dependencies":[],"outdated":false})
}

#[test]
fn current_libraries_do_not_connect_unrelated_database_racks() {
    let (_root, id) = fixture();
    let mut selected = info();
    selected["dependencies"] = json!(["homebrew/core/openssl"]);
    let mut db = library("mariadb");
    db["dependencies"] = json!(["ssl"]);
    let mut ssl = library("openssl");
    ssl["oldnames"] = json!(["ssl"]);
    let build = |items| {
        let mut snapshot = row(&id, &selected);
        impact::verify(&mut snapshot, items, |_| {
            panic!("unexpected dependency query")
        })
        .unwrap();
        snapshot
    };
    let current = build(vec![selected.clone(), db.clone(), ssl.clone()]);
    assert_eq!(current.affected_racks, [id.cellar.join("php")]);
    ssl["outdated"] = json!(true);
    let affected = build(vec![selected.clone(), db.clone(), ssl.clone()]);
    assert_eq!(
        affected.affected_racks,
        ["mariadb", "openssl", "php"].map(|name| id.cellar.join(name))
    );
    assert_eq!(
        affected,
        build(vec![ssl.clone(), db.clone(), selected.clone()])
    );
    db["revision"] = json!(3);
    assert_ne!(
        affected.fingerprint,
        build(vec![selected.clone(), db, ssl]).fingerprint
    );
}

#[test]
fn missing_build_aliases_and_recommended_dependencies_are_resolved_recursively() {
    let (_root, id) = fixture();
    let mut selected = info();
    selected["build_dependencies"] = json!(["pkg-config"]);
    let mut snapshot = row(&id, &selected);
    impact::verify(&mut snapshot,vec![selected],|names| {
        assert_eq!(names.len(),1);
        if names.contains("pkg-config") {
            Ok(vec![json!({"name":"pkgconf","full_name":"pkgconf","installed":[],"aliases":["pkg-config"],"recommended_dependencies":["helper"]})])
        } else {
            assert!(names.contains("helper"));
            Ok(vec![json!({"name":"helper","full_name":"helper","installed":[],"dependencies":["php"]})])
        }
    }).unwrap();
    assert_eq!(
        snapshot.affected_racks,
        ["helper", "php", "pkgconf"].map(|name| id.cellar.join(name))
    );
}

#[test]
fn reject_missing_target_changed_tap_or_version_and_incomplete_metadata() {
    let (_root, id) = fixture();
    let mut snapshot = row(&id, &info());
    let mut selected = info();
    for items in [vec![], vec![library("other")], vec![library("php")]] {
        assert!(impact::verify(&mut snapshot, items, |_| panic!()).is_err());
    }
    for (key, value) in [
        ("tap", json!("vendor/tap")),
        ("full_name", json!("vendor/tap/php")),
        ("installed", json!([])),
        ("dependencies", json!(false)),
        ("dependencies", json!(["--help"])),
    ] {
        let mut invalid = info();
        invalid[key] = value;
        assert!(impact::verify(&mut snapshot, vec![invalid], |_| panic!()).is_err());
    }
    selected["dependencies"] = json!(["unknown"]);
    assert!(impact::verify(&mut snapshot, vec![selected.clone()], |_| Ok(vec![])).is_err());
    assert!(
        impact::verify(&mut snapshot, vec![selected.clone()], |_| Ok(vec![
            selected.clone()
        ]))
        .is_err()
    );
}

#[test]
fn stop_after_twelve_rounds_or_before_requesting_more_than_a_thousand_rows() {
    let (_root, id) = fixture();
    let mut selected = info();
    selected["dependencies"] = json!(["dep0"]);
    let mut snapshot = row(&id, &selected);
    let mut calls = 0;
    assert!(impact::verify(&mut snapshot,vec![selected.clone()],|_|{
        let name=format!("dep{calls}");
        calls+=1;
        Ok(vec![json!({"name":name,"full_name":name,"installed":[],"dependencies":[format!("dep{calls}")]})])
    }).is_err());
    assert_eq!(calls, 12);
    let mut crowded = vec![selected];
    crowded.extend((0..1000).map(|i| library(&format!("installed{i}"))));
    assert!(impact::verify(&mut snapshot, crowded, |_| panic!()).is_err());
}

#[test]
fn conflicting_duplicate_metadata_cannot_hide_a_reverse_dependency() {
    let (_root, id) = fixture();
    let first = library("server");
    let mut changed = first.clone();
    changed["dependencies"] = json!(["php"]);
    let mut snapshot = row(&id, &info());
    assert!(
        impact::verify(
            &mut snapshot,
            vec![info(), first.clone(), changed],
            |_| panic!()
        )
        .is_err()
    );
    impact::verify(
        &mut snapshot,
        vec![info(), first.clone(), first],
        |_| panic!(),
    )
    .unwrap();
}

#[test]
fn link_conflicts_require_matching_prefix_keg_and_link_intent() {
    let (_root, id) = fixture();
    let mut selected = info();
    selected["conflicts_with"] = json!(["mysql", "php", "mysql", "absent"]);
    let mut other = library("mysql");
    other["linked_keg"] = json!("1");
    let build = |item: &Value, db: &Value| {
        let mut snapshot = row(&id, item);
        impact::verify(
            &mut snapshot,
            vec![item.clone(), db.clone()],
            |_| unreachable!(),
        )?;
        Ok::<_, Error>(snapshot)
    };
    let keg = id.cellar.join("mysql/1");
    fs::create_dir_all(&keg).unwrap();
    let opt = id.prefix.join("opt/mysql");
    let linked = id.prefix.join("var/homebrew/linked/mysql");
    fs::create_dir_all(opt.parent().unwrap()).unwrap();
    fs::create_dir_all(linked.parent().unwrap()).unwrap();
    symlink(&keg, &opt).unwrap();
    assert!(build(&selected, &other).unwrap().conflicts.is_empty());
    symlink(&keg, &linked).unwrap();
    let receipt = keg.join("INSTALL_RECEIPT.json");
    assert!(build(&selected, &other).is_err());
    fs::write(&receipt, r#"{"source":{"tap":"other/tap"}}"#).unwrap();
    assert!(build(&selected, &other).is_err());
    fs::write(
        &receipt,
        r#"{"source":{"tap":"homebrew/core"},"arch":"wrong"}"#,
    )
    .unwrap();
    assert!(build(&selected, &other).is_err());
    fs::write(&receipt, r#"{"source":{"tap":"homebrew/core"}}"#).unwrap();
    let preview = build(&selected, &other).unwrap();
    assert_eq!(preview.conflicts.len(), 1);
    assert!(preview.affected_racks.contains(&id.cellar.join("mysql")));
    other["linked_keg"] = json!("2");
    assert!(build(&selected, &other).is_err());
    selected["keg_only"] = json!(true);
    assert!(build(&selected, &other).unwrap().conflicts.is_empty());
    selected["keg_only"] = json!(false);
    symlink(id.cellar.join("php/8.5.7"), id.prefix.join("opt/php")).unwrap();
    assert!(build(&selected, &other).unwrap().conflicts.is_empty());
}
