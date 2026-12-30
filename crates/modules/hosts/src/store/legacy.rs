//! Import the original registration through the same revision owner as ordinary Sites.
use super::{Document, Site, SiteDraft, SiteList, Sites, id};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub struct LegacySiteBackup {
    pub digest: String,
    pub rows: Vec<Value>,
}

pub type ReadLegacySiteBackup = Arc<dyn Fn(&Path) -> Result<LegacySiteBackup> + Send + Sync>;

#[cfg(any(windows, test))]
mod selection;
#[cfg(windows)]
pub use selection::SiteBackupSelection;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Confirmation {
    token: String,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Status {
    Ready,
    NeedsReview,
    Existing,
    Conflict,
    Unsupported,
    Invalid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: Option<String>,
    name: String,
    status: Status,
    custom_rewrite: bool,
    archived_vhost: bool,
    ambiguous_vhost: bool,
}

#[derive(Serialize)]
pub(crate) struct Preview {
    token: String,
    entries: Vec<Entry>,
    count: usize,
}

struct Plan {
    token: String,
    path: PathBuf,
    digest: String,
    revision: Option<String>,
    rows: Vec<Value>,
}

pub(crate) struct Import {
    read: ReadLegacySiteBackup,
    pending: Mutex<Option<Plan>>,
}

impl Import {
    pub(crate) fn new(read: ReadLegacySiteBackup) -> Self {
        Self {
            read,
            pending: Mutex::default(),
        }
    }

    pub(crate) fn preview(&self, sites: &Sites, source: Source) -> Result<Preview> {
        let backup = (self.read)(&source.path)?;
        let _edit = lock(&sites.edit)?;
        let doc = sites.read_for_preview()?;
        let (rows, entries) = merge(sites, &doc, backup.rows);
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|error| Error::new("random", error))?;
        let token = format!("{:032x}", u128::from_be_bytes(nonce));
        let count = rows.len();
        *lock(&self.pending)? = Some(Plan {
            token: token.clone(),
            path: source.path,
            digest: backup.digest,
            revision: doc.revision().map(str::to_owned),
            rows,
        });
        Ok(Preview {
            token,
            entries,
            count,
        })
    }

    pub(crate) fn cancel(&self, args: Confirmation) -> Result<bool> {
        let mut plan = lock(&self.pending)?;
        if plan.as_ref().is_some_and(|plan| plan.token == args.token) {
            plan.take();
            return Ok(true);
        }
        Ok(false)
    }

    pub(crate) fn apply(&self, sites: &Sites, args: Confirmation) -> Result<SiteList> {
        let plan = {
            let mut pending = lock(&self.pending)?;
            if pending.as_ref().is_none_or(|plan| plan.token != args.token) {
                return Err(Error::new("staleImport", "Preview the site backup again"));
            }
            pending
                .take()
                .ok_or_else(|| Error::new("conflict", "Site import expired"))?
        };
        let source = (self.read)(&plan.path)?;
        let changed = || {
            Error::new(
                "importConflict",
                "The backup or site files changed after preview",
            )
        };
        if source.digest != plan.digest {
            return Err(changed());
        }
        if plan.rows.is_empty() {
            let _edit = lock(&sites.edit)?;
            return Ok(sites.read_for_preview()?.list());
        }
        sites.update(plan.revision.as_deref(), |doc| {
            let (rows, _) = merge(sites, doc, source.rows);
            if rows != plan.rows {
                return Err(changed());
            }
            doc.rows.extend(rows);
            Ok(())
        })
    }
}

#[derive(Default)]
struct Listeners(BTreeMap<(usize, bool, u16), BTreeSet<String>>);

impl Listeners {
    fn ports(draft: &SiteDraft) -> impl Iterator<Item = (usize, bool, u16)> {
        draft
            .ports()
            .into_iter()
            .enumerate()
            .flat_map(|(engine, (http, https))| {
                [(engine, false, http), (engine, true, https)]
                    .into_iter()
                    .filter(|(_, _, port)| *port != 0)
            })
    }

    fn conflicts(&self, draft: &SiteDraft) -> bool {
        Self::ports(draft).any(|(engine, tls, port)| {
            self.0.contains_key(&(engine, !tls, port))
                || self.0.get(&(engine, tls, port)).is_some_and(|owners| {
                    draft
                        .names()
                        .any(|name| owners.contains(&name.to_ascii_lowercase()))
                })
        })
    }

    fn insert(&mut self, draft: &SiteDraft) {
        for key in Self::ports(draft) {
            self.0
                .entry(key)
                .or_default()
                .extend(draft.names().map(str::to_ascii_lowercase));
        }
    }
}

fn candidate(row: &mut Value) -> std::result::Result<Site, Status> {
    let fields = row.as_object_mut().ok_or(Status::Invalid)?;
    match fields.get("type") {
        None => (),
        Some(Value::String(kind)) if kind.is_empty() || kind == "php" => (),
        Some(Value::String(_)) => return Err(Status::Unsupported),
        _ => return Err(Status::Invalid),
    }
    for (field, archived) in [
        ("flyenvVhost", false),
        ("flyenvArchivedVhost", true),
        ("flyenvSavedVhost", true),
    ] {
        if let Some(map) = fields.get(field) {
            let values = map.as_object().ok_or(Status::Invalid)?;
            for (kind, content) in values {
                let text = content.as_str().ok_or(Status::Invalid)?;
                let valid = if archived {
                    matches!(kind.as_str(), "nginx" | "apache" | "rewrite")
                } else {
                    super::vhost::Engine::accepts(kind, text)
                };
                if !valid {
                    return Err(Status::Invalid);
                }
            }
        }
    }
    fields.remove("flyenvAmbiguousVhost");
    // Never activate the path from an imported file. Preserve a review
    // requirement when a native backup lacks a portable PHP series.
    let had_runtime = fields.remove("phpBin").is_some_and(|bin| !bin.is_null())
        || fields.get("flyenvUnresolvedPhp").is_some_and(|v| v == true);
    fields.remove("legacyReview");
    // Only a locally generated subdomain can retain the manual SSL settings
    // with an intentionally empty key pair. A backup is an untrusted draft.
    if let Some(ssl) = fields.get_mut("ssl").and_then(Value::as_object_mut) {
        ssl.remove("parkedWithoutPair");
    }
    for key in ["name", "alias", "root"] {
        if !row[key].is_string() {
            return Err(Status::Invalid);
        }
    }
    if !row["useSSL"].is_boolean()
        || !row["port"].is_object()
        || !row["nginx"].is_object()
        || !row["ssl"].is_object()
    {
        return Err(Status::Invalid);
    }
    for name in [
        "nginx",
        "nginx_ssl",
        "apache",
        "apache_ssl",
        "caddy",
        "caddy_ssl",
        "frankenphp",
        "frankenphp_ssl",
    ] {
        if row["port"].get(name).is_some_and(|port| {
            !port.is_null() && port.as_u64().is_none_or(|p| p > u16::MAX.into())
        }) {
            return Err(Status::Invalid);
        }
    }
    let mut site = Site::from_row(row).ok_or(Status::Invalid)?;
    if had_runtime && site.draft.php_runtime().is_none() {
        row["flyenvUnresolvedPhp"] = json!(true);
        site.legacy_review = true;
    }
    let draft = &mut site.draft;
    draft.name = draft.name.trim().to_ascii_lowercase();
    draft.alias = draft.alias.trim().to_ascii_lowercase();
    draft.check_registration().map_err(|_| Status::Invalid)?;
    if draft
        .ports()
        .iter()
        .any(|(http, tls)| *http != 0 && http == tls)
    {
        return Err(Status::Invalid);
    }
    row["name"] = json!(draft.name);
    row["alias"] = json!(draft.alias);
    if row["nginx"]["rewrite"].as_str().is_some_and(|rewrite| {
        !rewrite.trim().is_empty() && crate::nginx::stored(&row["nginx"]).is_none()
    }) {
        // Keep custom source text in the registry, but don't expose it as a live
        // site when the typed provider can only render compiled-in presets.
        site.legacy_review = true;
    }
    if let Some(root) = draft.root.canonicalize().ok().filter(|root| root.is_dir()) {
        row["root"] = json!(root);
    } else {
        site.legacy_review = true;
    }
    if draft.use_ssl && (draft.auto_ssl == Some(true) || draft.check_certificate_paths().is_err()) {
        site.legacy_review = true;
    } else if draft.use_ssl
        && !draft.cert.as_os_str().is_empty()
        && !draft.key.as_os_str().is_empty()
    {
        // The old auto-CA belongs to the old data owner. An explicit edit can issue a native leaf.
        match (draft.cert.canonicalize(), draft.key.canonicalize()) {
            (Ok(cert), Ok(key)) if cert.is_file() && key.is_file() => {
                row["ssl"]["cert"] = json!(cert);
                row["ssl"]["key"] = json!(key);
            }
            _ => site.legacy_review = true,
        }
    }
    if site.legacy_review {
        row["legacyReview"] = json!(true);
    }
    Ok(site)
}

fn merge(sites: &Sites, doc: &Document, imported: Vec<Value>) -> (Vec<Value>, Vec<Entry>) {
    let mut listeners = Listeners::default();
    for site in doc
        .list()
        .items
        .into_iter()
        .filter(|site| !site.legacy_review)
    {
        listeners.insert(&site.draft);
    }
    let existing: BTreeMap<_, _> = doc
        .rows
        .iter()
        .filter_map(|row| Some((id(row)?, row)))
        .collect();
    let mut ids: BTreeSet<_> = existing
        .keys()
        .map(|key| key.to_ascii_lowercase())
        .collect();
    let mut additions = Vec::new();
    let entries = imported
        .into_iter()
        .map(|mut row| {
            let mut entry = Entry {
                id: id(&row),
                name: row["name"].as_str().unwrap_or_default().to_owned(),
                status: Status::Invalid,
                custom_rewrite: false,
                archived_vhost: row["flyenvArchivedVhost"].is_object()
                    || row["flyenvSavedVhost"].is_object(),
                ambiguous_vhost: row["flyenvAmbiguousVhost"] == true,
            };
            match candidate(&mut row) {
                Err(status) => entry.status = status,
                Ok(site) => {
                    entry.name = site.draft.name.clone();
                    entry.custom_rewrite = site.draft.nginx_rewrite.is_none()
                        && row["nginx"]["rewrite"]
                            .as_str()
                            .is_some_and(|rewrite| !rewrite.is_empty());
                    entry.status = if let Some(old) = existing.get(&site.id) {
                        if *old == &row {
                            Status::Existing
                        } else {
                            Status::Conflict
                        }
                    } else if !ids.insert(site.id.to_ascii_lowercase())
                        || sites.vhost_id_occupied(&site)
                        || (!site.legacy_review && listeners.conflicts(&site.draft))
                    {
                        Status::Conflict
                    } else {
                        additions.push(row);
                        if site.legacy_review {
                            Status::NeedsReview
                        } else {
                            listeners.insert(&site.draft);
                            Status::Ready
                        }
                    };
                }
            }
            entry
        })
        .collect();
    (additions, entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn backup() -> LegacySiteBackup {
        LegacySiteBackup {
            digest: "stable-backup".into(),
            rows: vec![json!({
                "id": 17,
                "type": "php",
                "name": "example.test",
                "alias": "",
                "root": "/missing/site/root",
                "useSSL": false,
                "port": {"nginx": 18080, "nginx_ssl": 0},
                "nginx": {"rewrite": ""},
                "ssl": {}
            })],
        }
    }

    #[test]
    fn native_php_backups_keep_the_portable_series_without_trusting_executable_paths() {
        let dir = tempfile::tempdir().unwrap();
        let sites = Sites::open(dir.path()).unwrap();
        let mut row = backup().rows.remove(0);
        row["root"] = json!(dir.path());
        row["phpBin"] = json!("/verified/sbin/php-fpm");
        let path = sites.directory.path.join("host.json");
        std::fs::write(&path, serde_json::to_vec(&[&row]).unwrap()).unwrap();
        let stable = std::fs::read(&path).unwrap();
        let mut unverified: Vec<Value> =
            serde_json::from_str(&sites.export_sites(&|| None).unwrap()).unwrap();
        let site = candidate(&mut unverified[0])
            .unwrap_or_else(|_| panic!("unexpected invalid registration"));
        assert!(site.legacy_review && site.draft.php_bin.is_none());
        assert!(unverified[0]["phpBin"].is_null());
        assert!(candidate(&mut unverified[0]).ok().unwrap().legacy_review);

        let list = || {
            Some(Arc::from([flyenv_module_api::service::Installation {
                bin: "/verified/sbin/php-fpm".into(),
                version: "8.4.15".into(),
                source: "local".into(),
                aliases: vec![],
                components: Default::default(),
                paths: Default::default(),
                in_path: false,
                in_environment: false,
                install_dir: "/verified".into(),
            }]))
        };
        let mut exported: Vec<Value> =
            serde_json::from_str(&sites.export_sites(&list).unwrap()).unwrap();
        assert_eq!(exported[0]["phpVersion"], 84);
        assert_eq!(exported[0]["phpVersionFull"], "8.4.15");
        let site = candidate(&mut exported[0]).ok().unwrap();
        assert!(!site.legacy_review);
        assert!(site.draft.php_bin.is_none());
        assert_eq!(site.draft.php_version, Some(84));
        assert_eq!(stable, std::fs::read(&path).unwrap());
    }

    #[test]
    fn preview_and_confirmation_do_not_adopt_an_orphaned_complete_document() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let source = || Source {
            path: "/backup/hosts-custom.json".into(),
        };
        let importer = Import::new(Arc::new(|_| Ok(backup())));
        let first = importer.preview(&sites, source()).unwrap();
        assert_eq!(first.count, 1);
        let file = sites.directory.path.join("vhost/caddy/17.conf");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "respond /old 200").unwrap();
        let result = importer.apply(&sites, Confirmation { token: first.token });
        assert!(matches!(result,Err(e) if e.code=="importConflict"));
        let next = importer.preview(&sites, source()).unwrap();
        assert_eq!(next.count, 0);
        assert!(matches!(next.entries[0].status, Status::Conflict));
        assert!(!sites.directory.path.join("host.json").exists());
        assert_eq!(std::fs::read_to_string(file).unwrap(), "respond /old 200");
    }

    #[test]
    fn preview_and_cancel_do_not_create_the_destination_registry() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let source = PathBuf::from("/backup/hosts-custom.json");
        let importer = Import::new(Arc::new(|_| Ok(backup())));
        let preview = importer.preview(&sites, Source { path: source }).unwrap();
        assert_eq!(preview.count, 1);
        assert!(!sites.directory.path.join("host.json").exists());
        assert!(
            importer
                .cancel(Confirmation {
                    token: preview.token
                })
                .unwrap()
        );
        assert!(!sites.directory.path.join("host.json").exists());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn import_keeps_network_errors_separate_from_web_application() {
        use flyenv_module_api::module::SoftwareModule;

        let home = tempfile::tempdir().unwrap();
        let sites = Arc::new(Sites::open(home.path()).unwrap());
        let host = crate::HostModule::new(sites.clone(), Arc::new(|_| panic!("no Web restart")))
            .with_legacy_backup(Arc::new(|_| Ok(backup())));
        let methods = host.operations();
        let call = |name: &str, args: &Value| -> Result<Value> {
            let raw = methods
                .iter()
                .find(|op| op.name == name)
                .unwrap()
                .invoke(&args.to_string())?;
            Ok(serde_json::from_str(&raw).unwrap())
        };
        let preview = call(
            "previewLegacySites",
            &json!({"path":"/backup/hosts-custom.json"}),
        )
        .unwrap();
        let token = json!({"token":preview["token"]});
        // This disposable data root is not enrolled with the system Helper.
        std::fs::write(
            home.path().join("site-network.json"),
            r#"{"writeHosts":false,"enabled":true,"ipv6":true}"#,
        )
        .unwrap();
        let imported = call("applyLegacySites", &token).unwrap();
        assert_eq!(imported["items"][0]["name"], "example.test");
        assert_eq!(imported["applyError"], Value::Null);
        let status = call("siteDnsStatus", &json!({})).unwrap();
        assert_eq!(status["available"], false);
        assert!(status["error"].is_string());
        assert!(call("applyLegacySites", &token).is_err());
        assert_eq!(sites.list().unwrap().items.len(), 1);
    }

    #[test]
    fn imported_park_flag_cannot_skip_the_manual_certificate_review() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let root = home.path().to_owned();
        let importer = Import::new(Arc::new(move |_| {
            let mut data = backup();
            let row = &mut data.rows[0];
            row["root"] = json!(root);
            row["useSSL"] = json!(true);
            row["autoSSL"] = json!(false);
            row["port"]["nginx_ssl"] = json!(18443);
            row["ssl"] = json!({"cert":"", "key":"", "parkedWithoutPair": true});
            Ok(data)
        }));
        let preview = importer
            .preview(
                &sites,
                Source {
                    path: PathBuf::from("/backup/hosts-custom.json"),
                },
            )
            .unwrap();
        let list = importer
            .apply(
                &sites,
                Confirmation {
                    token: preview.token,
                },
            )
            .unwrap();
        let row = &list.items[0];
        assert!(row.legacy_review);
        let result = sites.save(&list.revision, Some(&row.id), row.draft.clone());
        assert_eq!(result.err().unwrap().code, "certificate");
        assert!(!row.parked_without_pair);
        assert_eq!(sites.list().unwrap().revision, list.revision);
    }

    #[test]
    fn confirmed_import_creates_registry_and_keeps_unusable_sites_staged() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let importer = Import::new(Arc::new(|_| Ok(backup())));
        let preview = importer
            .preview(
                &sites,
                Source {
                    path: PathBuf::from("/backup/hosts-custom.json"),
                },
            )
            .unwrap();
        let list = importer
            .apply(
                &sites,
                Confirmation {
                    token: preview.token,
                },
            )
            .unwrap();
        assert!(sites.directory.path.join("host.json").is_file());
        assert_eq!(list.items.len(), 1);
        assert!(list.items[0].legacy_review);
        assert_eq!(list.items[0].id, "17");
    }

    #[test]
    fn unsupported_custom_rewrite_is_preserved_but_staged_for_review() {
        let root = tempfile::tempdir().unwrap();
        let mut row = backup().rows.remove(0);
        row["root"] = json!(root.path());
        row["nginx"]["rewrite"] = json!("location / { proxy_pass http://127.0.0.1:9000; }");
        let document = Document {
            path: PathBuf::new(),
            identity: String::new(),
            revision: String::new(),
            exists: false,
            rows: Vec::new(),
        };

        let sites = Sites::open(root.path()).unwrap();
        let (rows, entries) = merge(&sites, &document, vec![row]);

        assert_eq!(entries.len(), 1);
        assert!(matches!(entries[0].status, Status::NeedsReview));
        assert!(entries[0].custom_rewrite);
        assert!(rows[0]["legacyReview"].as_bool().unwrap());
        assert_eq!(
            rows[0]["nginx"]["rewrite"],
            "location / { proxy_pass http://127.0.0.1:9000; }"
        );
        let site = Site::from_row(&rows[0]).unwrap();
        assert!(site.legacy_review);
        assert!(site.draft.nginx_rewrite.is_none());
    }

    #[test]
    fn stale_preview_does_not_recreate_a_removed_registry() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        sites.list().unwrap();
        let importer = Import::new(Arc::new(|_| Ok(backup())));
        let preview = importer
            .preview(
                &sites,
                Source {
                    path: "/backup/host.json".into(),
                },
            )
            .unwrap();
        let destination = sites.directory.path.join("host.json");
        std::fs::remove_file(&destination).unwrap();
        assert_eq!(
            importer
                .apply(
                    &sites,
                    Confirmation {
                        token: preview.token
                    }
                )
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        assert!(!destination.exists());
    }

    #[test]
    fn oversized_output_is_rejected_before_creating_the_registry() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let importer = Import::new(Arc::new(|_| {
            let mut source = backup();
            let metadata = vec![vec![vec![0u8; 100]; 100]; 100];
            source.rows[0]["metadata"] = json!(metadata);
            assert!(serde_json::to_vec(&source.rows).unwrap().len() < 5 * 1024 * 1024);
            Ok(source)
        }));
        let preview = importer
            .preview(
                &sites,
                Source {
                    path: "/backup/host.json".into(),
                },
            )
            .unwrap();
        assert_eq!(
            importer
                .apply(
                    &sites,
                    Confirmation {
                        token: preview.token
                    }
                )
                .err()
                .unwrap()
                .code,
            "size"
        );
        assert!(!sites.directory.path.join("host.json").exists());
    }
}
