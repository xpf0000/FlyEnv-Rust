use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

#[test]
fn codex_flat_and_grouped_prefer_explicit_installed_rows() {
    for bytes in [
    br#"banner
[{"pluginId":"a@m"},{"name":"b"},{"id":"a@m","installed":true,"enabled":true,"description":"ok"},{"id":"a@m"},{"id":"--unsafe"}]"#.as_slice(),
    br#"{"installed":[{"id":"a@m"},{"name":"b"}],"available":[{"id":"a@m","installed":true,"enabled":true,"description":"ok"}]}"#
 ]{
  let rows=catalog::parse(Client::Codex,bytes).unwrap();
  assert_eq!(rows.len(),2);
  assert!(rows[0].installed&&rows[0].enabled);
  assert_eq!(rows[0].description,"ok");
  assert_eq!(rows[0].marketplace_name,"m");
  assert!(!rows[1].installed);
 }
    assert!(catalog::parse(Client::Codex, b"broken [").is_err());
}
#[test]
fn claude_catalog_and_cli_actions_are_independent_of_marketplace_file() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::fixture(Client::ClaudeCode, temp.path().canonicalize().unwrap()).unwrap();
    let bin = paths.home.join("bin/claude");
    fs::create_dir(bin.parent().unwrap()).unwrap();
    fs::write(&bin,r#"#!/bin/sh
printf '%s\n' "$@" > "$HOME/args"
if [ "$2" = list ]; then
echo '[banner] {"installed":[{"id":"a@m","enabled":false},{"id":"b@local"}],"available":[{"pluginId":"a@m","name":"Display","installCount":"12"},{"id":"c"}]}'
fi
"#).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let dir = paths.config.join("plugins");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("known_marketplaces.json");
    fs::write(
        &file,
        br#"{"m":{"source":{"repo":"org/repo","url":"ignored"}}}"#,
    )
    .unwrap();
    let markets = catalog::marketplaces(&paths).unwrap();
    assert_eq!(markets[0].source, "org/repo");
    fs::remove_file(&file).unwrap();
    symlink(&bin, &file).unwrap();
    assert!(catalog::marketplaces(&paths).is_err());
    let store = Plugins::default();
    let rows = store.list(Client::ClaudeCode, &paths).unwrap();
    let argv = || fs::read_to_string(paths.home.join("args")).unwrap();
    assert_eq!(argv(), "plugin\nlist\n--available\n--json\n");
    assert_eq!(rows.len(), 3);
    assert!(rows[0].installed && !rows[0].enabled);
    assert_eq!(rows[0].name, "Display");
    assert_eq!(rows[0].install_count, 12);
    assert!(!rows[1].installed);
    assert!(rows[2].enabled);
    assert_eq!(rows[2].name, "b");
    let change = |id: &str, action| {
        store.change(
            Client::ClaudeCode,
            &paths,
            Change {
                plugin_id: id.into(),
                action,
            },
        )
    };
    assert!(change("a@m", Action::Enable).unwrap());
    assert!(change("a@m", Action::Enable).is_err());
    assert!(change("c", Action::Uninstall).is_err());
    assert!(change("unknown", Action::Enable).is_err());
    assert_eq!(argv(), "plugin\nenable\na@m\n");
}
#[test]
fn client_specific_argv() {
    for (client, expected) in [
        (
            Client::ClaudeCode,
            ["install", "enable", "disable", "uninstall"],
        ),
        (Client::Codex, ["add", "add", "remove", "remove"]),
    ] {
        assert_eq!(
            [
                None,
                Some(Action::Enable),
                Some(Action::Disable),
                Some(Action::Uninstall)
            ]
            .map(|a| verb(client, a).unwrap()),
            expected
        );
    }
    assert!(verb(Client::Kimi, None).is_err());
}
