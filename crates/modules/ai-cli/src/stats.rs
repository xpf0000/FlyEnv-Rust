//! OpenCode/Stats.vue and Providers.vue at c39c72d. Both are read-only.
use super::{AiCli, Client, Empty, ModuleOperation, Paths, Result, run_cli};
use regex::Regex;
use serde::{
    Deserialize, Serialize,
    de::{MapAccess, Visitor},
};
use std::{
    fmt,
    fs::OpenOptions,
    io::{BufReader, Read},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    sync::LazyLock,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatsRequest {
    days: u32,
}

#[derive(Serialize)]
struct StatRow {
    label: String,
    value: String,
}

#[derive(Serialize)]
struct StatGroup {
    title: String,
    rows: Vec<StatRow>,
}

#[derive(Serialize)]
struct ProviderItem {
    id: String,
    name: String,
    r#type: String,
}

impl AiCli {
    pub(super) fn stats_operations(&self) -> Vec<ModuleOperation<'_>> {
        if self.client != Client::OpenCode {
            return Vec::new();
        }
        vec![
            ModuleOperation::new("getStats", |req: StatsRequest| {
                stats(&self.paths()?, req.days)
            }),
            ModuleOperation::new("listProviders", |_: Empty| Ok(providers(&self.paths()?))),
        ]
    }
}

fn stats(paths: &Paths, days: u32) -> Result<Vec<StatGroup>> {
    let mut args = vec!["stats", "--models"];
    let count;
    if days > 0 {
        count = days.to_string();
        args.extend(["--days", count.as_str()]);
    }
    match run_cli(Client::OpenCode, paths, &args) {
        Ok(output) => Ok(parse_stats(&String::from_utf8_lossy(&output))),
        Err(e) if matches!(e.code, "missing" | "cli") => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn parse_stats(output: &str) -> Vec<StatGroup> {
    static ANSI: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"\x1b\[[0-9;]*[A-Za-z]|\r").ok());
    static TITLE: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"^\s*│\s*([A-Z][A-Z &]+[A-Z])\s*│\s*$").ok());
    static ROW: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"^\s*│\s*(.+?)\s{2,}(\S.*?)\s*│\s*$").ok());
    let mut groups = Vec::new();
    let (Some(ansi), Some(title), Some(row)) = (ANSI.as_ref(), TITLE.as_ref(), ROW.as_ref()) else {
        return vec![];
    };
    for line in ansi.replace_all(output, "").split('\n') {
        if let Some(c) = title.captures(line) {
            groups.push(StatGroup {
                title: c[1].trim().into(),
                rows: Vec::new(),
            });
        } else if let Some(group) = groups.last_mut()
            && let Some(c) = row.captures(line)
        {
            let label = c[1].trim();
            if !label.chars().all(|c| matches!(c, '─' | '━')) {
                group.rows.push(StatRow {
                    label: label.into(),
                    value: c[2].trim().into(),
                });
            }
        }
    }
    groups
}

// Visit the original object in file order. Drop all credential fields here,
// including malformed nested "type" values. Never include input in errors.
struct Providers;
impl<'de> Visitor<'de> for Providers {
    type Value = Vec<ProviderItem>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenCode provider map")
    }
    fn visit_map<M: MapAccess<'de>>(
        self,
        mut map: M,
    ) -> std::result::Result<Self::Value, M::Error> {
        let mut rows = Vec::new();
        while let Some((id, value)) = map.next_entry::<String, serde_json::Value>()? {
            rows.push(ProviderItem {
                name: id.clone(),
                id,
                r#type: value["type"].as_str().unwrap_or("api").into(),
            });
        }
        Ok(rows)
    }
}

fn providers(paths: &Paths) -> Vec<ProviderItem> {
    use serde::Deserializer;
    const LIMIT: u64 = 8 * 1024 * 1024;
    let Ok(file) = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK)
        .open(paths.data.join("auth.json"))
    else {
        return Vec::new();
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.nlink() == 1 && m.len() <= LIMIT)
    {
        return Vec::new();
    }
    let mut de = serde_json::Deserializer::from_reader(BufReader::new(file.take(LIMIT)));
    de.deserialize_map(Providers)
        .and_then(|rows| de.end().map(|()| rows))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, to_value};
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    #[test]
    fn recognizes_box_titles_ansi_crlf_and_unknown_fields() {
        let rows = parse_stats(
            "│Outside   ignored│\n│ \x1b[1;32mOVERVIEW\x1b[0m │\r\n│Sessions    3  │\r\n│━━─  9│\n│No separator│\n│ COST & TOKENS │\n│Future field   5 USD │\n│ MODEL USAGE │",
        );
        assert_eq!(
            to_value(rows).unwrap(),
            json!([
                {"title":"OVERVIEW","rows":[{"label":"Sessions","value":"3"}]},
                {"title":"COST & TOKENS","rows":[{"label":"Future field","value":"5 USD"}]},
                {"title":"MODEL USAGE","rows":[]}
            ])
        );
        assert!(parse_stats("bad output").is_empty());
        assert!(serde_json::from_str::<StatsRequest>(r#"{"days":-1}"#).is_err());
        assert!(
            serde_json::from_str::<StatsRequest>(r#"{"days":7,"command":"anything"}"#).is_err()
        );
    }

    #[test]
    fn command_uses_fixture_and_selected_days() -> Result<()> {
        let root = tempfile::tempdir()?;
        let paths = Paths::fixture(Client::OpenCode, root.path().canonicalize()?)?;
        let tool = paths.home.join("bin/opencode");
        fs::create_dir_all(tool.parent().unwrap())?;
        fs::write(
            &tool,
            "#!/bin/sh\nprintf '│ OVERVIEW │\\n│Args  %s │\\n' \"$*\"\n",
        )?;
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o700))?;
        for (days, expected) in [
            (0, "stats --models"),
            (7, "stats --models --days 7"),
            (30, "stats --models --days 30"),
        ] {
            assert_eq!(stats(&paths, days)?[0].rows[0].value, expected);
        }
        fs::write(&tool, "#!/bin/sh\nexit 1\n")?;
        assert!(stats(&paths, 0)?.is_empty());
        Ok(())
    }

    #[test]
    fn providers_redact_credentials_preserve_order_and_reject_links() -> Result<()> {
        let root = tempfile::tempdir()?;
        let paths = Paths::fixture(Client::OpenCode, root.path().canonicalize()?)?;
        let auth = paths.data.join("auth.json");
        assert!(providers(&paths).is_empty());
        assert!(!paths.data.exists());
        fs::create_dir_all(&paths.data)?;
        fs::write(
            &auth,
            r#"{"z":{"type":"oauth","key":"secret","refresh":"hidden"},"a":null,"b":{"type":{"access":"private"}}}"#,
        )?;
        assert_eq!(
            to_value(providers(&paths)).unwrap(),
            json!([
                {"id":"z","name":"z","type":"oauth"},{"id":"a","name":"a","type":"api"},{"id":"b","name":"b","type":"api"}
            ])
        );
        let other = paths.home.join("other");
        fs::rename(&auth, &other)?;
        symlink(&other, &auth)?;
        assert!(providers(&paths).is_empty());
        fs::remove_file(&auth)?;
        fs::write(&auth, r#"{"a":{}} trailing"#)?;
        assert!(providers(&paths).is_empty());
        Ok(())
    }
}
