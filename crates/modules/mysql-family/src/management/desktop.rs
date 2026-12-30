//! Mysql/Manage/manage.ts stores both MySQL and MariaDB by the exact
//! verified server path. Never associate two installations by version alone.
use super::{Path, Result, Settings, credential, invalid};
use serde_json::Value;

pub(super) fn settings(source: &Value, bin: &Path) -> Result<Option<Settings>> {
    let target = bin
        .to_str()
        .ok_or_else(|| invalid("Invalid SQL installation"))?;
    // Unix FlyEnv keeps the wrapper in item.bin even though the version
    // command runs the server binary beside it. Both spellings must stay
    // inside the exact, already verified installation.
    let wrapper = match bin.file_name().and_then(|n| n.to_str()) {
        Some("mysqld") => Some(bin.with_file_name("mysqld_safe")),
        Some("mariadbd") => Some(bin.with_file_name("mariadbd-safe")),
        _ => None,
    };
    let field = |name: &str| {
        let values = source.get(name)?;
        values
            .get(target)
            .or_else(|| values.get(wrapper.as_ref()?.to_str()?))
    };
    let bad = || invalid("Unreadable desktop SQL settings");
    let mut settings = Settings::default();
    let mut present = false;
    if let Some(users) = field("userPassword") {
        for (user, password) in users.as_object().ok_or_else(bad)? {
            let password = password.as_str().ok_or_else(bad)?;
            credential(user, password)?;
            settings.passwords.insert(user.clone(), password.to_owned());
        }
        present = true;
    }
    if let Some(rows) = field("databaseSaved") {
        for row in rows.as_array().ok_or_else(bad)? {
            let database = row["database"].as_str().ok_or_else(bad)?;
            let user = row["user"].as_str().unwrap_or_default();
            let mark = row["mark"].as_str().unwrap_or_default();
            settings
                .notes
                .insert(database.to_string(), (user.to_string(), mark.to_string()));
        }
        present = true;
    }
    if let Some(path) = field("backupDir") {
        // The backup operation rechecks this path before any write.
        settings.directory = path.as_str().ok_or_else(bad)?.to_owned();
        present = true;
    }
    Ok(present.then_some(settings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn only_the_selected_bin_contributes_settings() -> Result<()> {
        let data = json!({
            "userPassword":{"/a/mysqld":{"user":"fixture-a"},"/b/mysqld":{"user":"fixture-b"}},
            "databaseSaved":{"/a/mysqld":[{"database":"app","user":"user","mark":"备注"}]},
            "backupDir":{"/a/mysqld":"/somewhere"}
        });
        let one = settings(&data, Path::new("/a/mysqld"))?.unwrap();
        assert_eq!(one.notes["app"].1, "备注");
        assert_eq!(one.passwords["user"], "fixture-a");
        assert_eq!(one.directory, "/somewhere");
        let two = settings(&data, Path::new("/b/mysqld"))?.unwrap();
        assert_eq!(two.passwords["user"], "fixture-b");
        assert!(two.notes.is_empty() && two.directory.is_empty());
        assert!(settings(&data, Path::new("/c/mysqld"))?.is_none());
        let safe = json!({"backupDir":{"/a/mysqld_safe":"/aa","/b/mariadbd-safe":"/bb",
            "/c/mysqld":"/cc","/c/mysqld_safe":"/c-old"}});
        for (bin, dir) in [
            ("/a/mysqld", "/aa"),
            ("/b/mariadbd", "/bb"),
            ("/c/mysqld", "/cc"),
        ] {
            assert_eq!(settings(&safe, Path::new(bin))?.unwrap().directory, dir);
        }
        assert!(settings(&safe, Path::new("/a/mariadbd"))?.is_none());
        Ok(())
    }
}
