use super::*;
use std::collections::BTreeSet;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Create {
    pub bin: PathBuf,
    pub generation: u64,
    database: String,
    user: String,
    password: String,
    charset: String,
    collation: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    database: String,
    user: String,
    users: Vec<String>,
    mark: String,
    has_password: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Listing {
    rows: Vec<Row>,
    backup_dir: String,
}

fn token(x: &str) -> bool {
    !x.is_empty() && x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn hex_string(s: &str) -> Result<String> {
    let bad = || Error::new("sql", "Unexpected SQL identifier");
    let bytes = s
        .as_bytes()
        .chunks(2)
        .map(|chunk| {
            if chunk.len() != 2 {
                return Err(bad());
            }
            u8::from_str_radix(std::str::from_utf8(chunk).map_err(|_| bad())?, 16)
                .map_err(|_| bad())
        })
        .collect::<Result<Vec<_>>>()?;
    String::from_utf8(bytes).map_err(|_| bad())
}
impl Settings {
    fn reconcile(&mut self, accounts: &BTreeSet<String>, names: &[String]) -> bool {
        // The authenticated administrator should always be present. An empty
        // user result is not evidence that saved settings should be deleted.
        if accounts.is_empty() {
            return false;
        }
        let old = (self.notes.len(), self.passwords.len());
        self.passwords.retain(|k, _| accounts.contains(k));
        self.notes.retain(|k, _| names.contains(k));
        old != (self.notes.len(), self.passwords.len())
    }
}

impl Session<'_> {
    pub(super) fn list(&mut self) -> Result<Listing> {
        let privileges = [
            "Select",
            "Insert",
            "Update",
            "Delete",
            "Create",
            "Drop",
            "References",
            "Index",
            "Alter",
            "Create_tmp_table",
            "Lock_tables",
            "Create_view",
            "Show_view",
            "Create_routine",
            "Alter_routine",
            "Execute",
            "Event",
            "Trigger",
        ]
        .map(|p| format!("BINARY {p}_priv='Y'"))
        .join(" AND ");
        let answer=self.admin(&format!("SELECT 'D',HEX(SCHEMA_NAME) FROM information_schema.SCHEMATA WHERE SCHEMA_NAME NOT IN ('mysql','information_schema','performance_schema','sys');
 SELECT 'P',HEX(Db),HEX(User) FROM mysql.db WHERE {privileges};
 SELECT 'G',HEX(User) FROM mysql.user WHERE {privileges};
 SELECT 'A',HEX(User) FROM mysql.user;"))?;
        let mut names = vec![];
        let mut direct = BTreeMap::<String, Vec<String>>::new();
        let mut globals = vec![];
        let mut accounts = BTreeSet::new();
        for line in answer.lines() {
            match line.split('\t').collect::<Vec<_>>().as_slice() {
                ["D", d] => names.push(hex_string(d)?),
                ["P", d, u] => direct
                    .entry(hex_string(d)?.replace('\\', ""))
                    .or_default()
                    .push(hex_string(u)?),
                ["G", u] => globals.push(hex_string(u)?),
                ["A", u] => {
                    accounts.insert(hex_string(u)?);
                }
                _ => return Err(Error::new("sql", "Unexpected grant response")),
            }
        }
        if self.settings.reconcile(&accounts, &names) {
            self.save()?;
        }
        let rows = names
            .into_iter()
            .map(|database| {
                let mut users = vec![];
                for user in direct
                    .remove(&database)
                    .unwrap_or_default()
                    .iter()
                    .chain(&globals)
                {
                    if !users.contains(user) {
                        users.push(user.clone())
                    }
                }
                let (user, mark) = self
                    .settings
                    .notes
                    .get(&database)
                    .filter(|(u, _)| users.contains(u))
                    .cloned()
                    .unwrap_or_else(|| {
                        (
                            users.first().cloned().unwrap_or_else(|| "root".into()),
                            String::new(),
                        )
                    });
                Row {
                    database,
                    has_password: !self.password(&user).is_empty(),
                    user,
                    users,
                    mark,
                }
            })
            .collect();
        Ok(Listing {
            rows,
            backup_dir: self.settings.directory.clone(),
        })
    }

    pub(super) fn create(&mut self, r: &Create) -> Result<bool> {
        let valid = |name: &str, max| {
            (3..=max).contains(&name.len())
                && token(name)
                && name.as_bytes()[0].is_ascii_alphabetic()
        };
        if !valid(&r.database, 64)
            || !valid(&r.user, 32)
            || r.user == "root"
            || r.password.chars().count() < 3
            || ["mysql", "information_schema", "performance_schema", "sys"]
                .contains(&r.database.to_ascii_lowercase().as_str())
            || !["utf8", "utf8mb4", "gbk", "big5"].contains(&r.charset.as_str())
            || !r.collation.is_empty() && !token(&r.collation)
        {
            return Err(invalid("Invalid database, account, charset or collation"));
        }
        let alter = alter(&r.user, &r.password)?;
        let collate = if r.collation.is_empty() {
            String::new()
        } else {
            format!(" COLLATE {}", r.collation)
        };
        let db = &r.database;
        let account = &r.user;
        // Database-level grants treat underscores as wildcards unless escaped.
        let grant = db.replace('_', "\\_");
        self.admin(&format!("SET SESSION sql_mode=TRIM(BOTH ',' FROM REPLACE(CONCAT(',',@@SESSION.sql_mode,','),',NO_BACKSLASH_ESCAPES,',','));
 FLUSH PRIVILEGES;
 CREATE DATABASE IF NOT EXISTS `{db}` CHARACTER SET {}{collate};
 CREATE USER IF NOT EXISTS '{account}'@'localhost' IDENTIFIED BY '{}';
 {alter}
 GRANT ALL PRIVILEGES ON `{grant}`.* TO '{account}'@'localhost';
 FLUSH PRIVILEGES;",r.charset,r.password.replace('\\',"\\\\")))?;
        self.settings
            .passwords
            .insert(r.user.clone(), r.password.clone());
        self.settings.notes.entry(r.database.clone()).or_default().0 = r.user.clone();
        self.save().map_err(|e| {
            Error::new(
                "save",
                format!("Database granted but settings not saved: {e}"),
            )
        })
    }
}

#[test]
fn account_reconciliation_keeps_settings_when_user_query_is_empty() {
    let mut settings = Settings::default();
    settings.passwords.insert("alice".into(), "saved".into());
    settings
        .notes
        .insert("project".into(), ("alice".into(), "memo".into()));
    assert!(!settings.reconcile(&BTreeSet::new(), &[]));
    assert_eq!(settings.passwords["alice"], "saved");
    assert_eq!(settings.notes["project"].1, "memo");
}
