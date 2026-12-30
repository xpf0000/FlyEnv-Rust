//! Private site definitions and web-server configuration inputs.
/// Linux can launch the web engines with CAP_NET_BIND_SERVICE. Other
/// platforms retain the existing secondary-engine port restriction.
pub const MIN_WEB_PORT: u16 = if cfg!(target_os = "linux") { 1 } else { 1024 };

mod apache;
mod caddy;
#[cfg(any(unix, windows))]
mod certificates;
#[cfg(any(target_os = "macos", windows))]
mod links;
mod nginx;
#[cfg(any(target_os = "linux", windows))]
mod reveal;
pub use apache::render_apache;
pub use caddy::{CaddyEngine, CaddyHosts, render_caddy};
mod registry;
#[cfg(target_os = "macos")]
pub use registry::bind_desktop_registry;
pub use registry::{read_registry, registry_path};
mod split_dns;
mod store;
#[cfg(any(target_os = "macos", windows))]
pub use store::backup::{MAX_SITE_BACKUP, export_site_backup};
pub use store::vhost::Engine as VhostEngine;
mod system_hosts;
mod writer;
#[cfg(windows)]
pub use certificates::windows_trust::{
    Authorize as WindowsSiteAuthorization, Trust as WindowsSiteTrust,
};
pub use nginx::{VirtualHosts, render_nginx};
pub use split_dns::site_startup_required;
#[cfg(unix)]
pub use store::SiteLogOwner;
#[cfg(any(unix, windows))]
pub use store::TomcatListing;
#[cfg(windows)]
pub use store::legacy::SiteBackupSelection;
#[cfg(any(target_os = "macos", windows))]
pub use store::legacy::{LegacySiteBackup, ReadLegacySiteBackup};
pub use store::{Site, SiteDetails, SiteDraft, SiteList, SitePhp, SiteProxy, Sites};
#[cfg(windows)]
pub use writer::windows::Authorize as WindowsHostsAuthorization;

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    fn site(root: &Path, port: u16) -> SiteDraft {
        SiteDraft {
            name: "Localhost".into(),
            alias: "alias.localhost".into(),
            root: root.into(),
            http_port: port,
            https_port: 0,
            apache_port: None,
            apache_https_port: None,
            caddy_port: None,
            caddy_https_port: None,
            frankenphp_port: None,
            frankenphp_https_port: None,
            reverse_proxy: None,
            use_ssl: false,
            auto_ssl: None,
            cert: Default::default(),
            key: Default::default(),
            php_bin: None,
            php_version: None,
            nginx_rewrite: None,
            details: None,
        }
    }

    #[test]
    fn fourth_site_uses_the_same_entitlement_as_tomcat_and_manual_sync_respects_ipv6() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let mut rev = sites.list().unwrap().revision;
        for n in 0..4 {
            let mut draft = site(temp.path(), 15080 + n);
            draft.name = format!("shop{n}.test");
            if n == 3 {
                assert_eq!(
                    sites.save(&rev, None, draft.clone()).err().unwrap().code,
                    "limit"
                );
            }
            rev = sites
                .save_with_entitlement(&rev, None, draft, || Ok(true), false)
                .unwrap()
                .revision;
        }
        fs::write(
            temp.path().join("site-network.json"),
            r#"{"enabled":false,"writeHosts":false,"ipv6":false}"#,
        )
        .unwrap();
        let entries = sites.hosts_entries().unwrap();
        assert_eq!(entries.lines().count(), 4);
        assert!(!entries.contains("::1"));
    }

    #[test]
    fn parked_children_have_distinct_ids_and_are_not_replaced_on_edit() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("project");
        fs::create_dir_all(project.join("api")).unwrap();
        fs::create_dir_all(project.join(".git")).unwrap();
        fs::write(project.join("index.php"), "test").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(temp.path(), project.join("escape")).unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let mut parent = site(&project, 18080);
        parent.name = "example.test".into();
        parent.alias = "shop.test, local.test".into();
        let revision = sites.list().unwrap().revision;
        let saved = sites
            .save_with_entitlement(&revision, None, parent.clone(), || Ok(false), true)
            .unwrap();
        assert_eq!(saved.items.len(), 2);
        let child = &saved.items[0];
        let master = &saved.items[1];
        assert_ne!(child.id, master.id);
        assert_eq!(child.draft.name, "api.example.test");
        assert_eq!(child.draft.alias, "api.shop.test\napi.local.test");
        assert_eq!(
            child.draft.root,
            project.join("api").canonicalize().unwrap()
        );
        for dir in ["beta", "web"] {
            fs::create_dir(project.join(dir)).unwrap();
        }
        let denied = sites.save_with_entitlement(
            &saved.revision,
            Some(&master.id),
            parent.clone(),
            || Ok(false),
            true,
        );
        assert_eq!(denied.err().unwrap().code, "limit");
        assert_eq!(sites.list().unwrap().revision, saved.revision);
        for dir in ["beta", "web"] {
            fs::remove_dir(project.join(dir)).unwrap();
        }
        parent.alias.clear();
        let again = sites
            .save_with_entitlement(
                &saved.revision,
                Some(&master.id),
                parent,
                || Ok(false),
                true,
            )
            .unwrap();
        assert_eq!(again.items.len(), 2);
        assert_eq!(again.items[0].id, child.id);
        assert!(sites.dns_names().unwrap().contains("api.shop.test"));
    }

    #[test]
    fn parked_sites_keep_manual_ssl_settings_without_reusing_the_parent_key() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let sites = Sites::open(&root).unwrap();
        let project = root.join("www");
        fs::create_dir_all(project.join("api")).unwrap();
        let mut parent = site(&project, 18080);
        parent.use_ssl = true;
        parent.auto_ssl = Some(false);
        parent.https_port = 18443;
        parent.apache_port = Some(19080);
        parent.apache_https_port = Some(19443);
        parent.caddy_port = Some(20080);
        parent.caddy_https_port = Some(20443);
        parent.cert = root.join("manual.crt");
        parent.key = root.join("manual.key");
        fs::write(&parent.cert, "manual").unwrap();
        fs::write(&parent.key, "manual").unwrap();
        let revision = sites.list().unwrap().revision;
        let saved = sites
            .save_with_entitlement(&revision, None, parent.clone(), || Ok(false), true)
            .unwrap();
        assert_eq!(saved.items.len(), 2);
        let saved = sites.list().unwrap();
        let child = &saved.items[0];
        assert_eq!(child.draft.name, "api.localhost");
        assert!(child.draft.use_ssl);
        assert_eq!(child.draft.https_port, parent.https_port);
        assert_eq!(child.draft.apache_https_port, parent.apache_https_port);
        assert!(child.draft.cert.as_os_str().is_empty() && child.draft.key.as_os_str().is_empty());
        assert_eq!(saved.items[1].draft.key, parent.key);
        let nginx = render_nginx(&saved, None, |_| unreachable!());
        assert!(nginx.warnings.is_empty(), "{:?}", nginx.warnings);
        assert!(
            nginx
                .text
                .include
                .contains("server_name api.alias.localhost api.localhost")
        );
        assert_eq!(
            nginx.text.include.matches("ssl_certificate_key ").count(),
            1
        );
        let apache = render_apache(&saved, &root, |_| unreachable!()).unwrap();
        assert!(apache.content.contains("ServerName api.localhost"));
        assert_eq!(apache.certificates.len(), 1);
        assert_eq!(apache.certificates[0].0, saved.items[1].id);
        for engine in [CaddyEngine::Caddy, CaddyEngine::FrankenPhp] {
            let config = render_caddy(&saved, engine, &root, |_| unreachable!()).unwrap();
            assert!(config.content.contains("https://api.localhost:20443"));
            assert_eq!(config.content.matches("tls internal").count(), 1);
            assert_eq!(config.tls.len(), 2);
        }
        let mut edited = child.draft.clone();
        edited.name = "app.localhost".into();
        let changed = sites
            .save(&saved.revision, Some(&child.id), edited.clone())
            .unwrap();
        edited.cert = parent.cert.clone();
        assert_eq!(
            sites
                .save(&changed.revision, Some(&child.id), edited.clone())
                .err()
                .unwrap()
                .code,
            "certificate"
        );
        edited.key = parent.key;
        let repaired = sites
            .save(&changed.revision, Some(&child.id), edited)
            .unwrap();
        // Neither a previously repaired child nor a direct new request can drop the pair.
        for key in [Some(child.id.as_str()), None] {
            assert_eq!(
                sites
                    .save(&repaired.revision, key, child.draft.clone())
                    .err()
                    .unwrap()
                    .code,
                "certificate"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn park_checks_entitlement_before_issuing_distinct_certificates() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let sites = Sites::open(&root).unwrap();
        let project = root.join("www");
        for label in ["api", "dev", "www"] {
            fs::create_dir_all(project.join(label)).unwrap();
        }
        let mut parent = site(&project, 18080);
        parent.name = "park.test".into();
        parent.alias = "alias.test".into();
        parent.use_ssl = true;
        parent.auto_ssl = Some(true);
        parent.https_port = 18443;
        let revision = sites.list().unwrap().revision;
        let denied =
            sites.save_with_entitlement(&revision, None, parent.clone(), || Ok(false), true);
        assert_eq!(denied.err().unwrap().code, "limit");
        assert_eq!(sites.list().unwrap().revision, revision);
        assert!(!root.join("hosts/certificates").exists());
        fs::remove_dir(project.join("dev")).unwrap();
        fs::remove_dir(project.join("www")).unwrap();
        let saved = sites
            .save_with_entitlement(&revision, None, parent, || Ok(false), true)
            .unwrap();
        assert_eq!(saved.items.len(), 2);
        let child = &saved.items[0].draft;
        assert_ne!(child.cert, saved.items[1].draft.cert);
        assert_ne!(child.key, saved.items[1].draft.key);
        assert!(child.cert.is_file() && child.key.is_file());
        let cert = std::process::Command::new("openssl")
            .args(["x509", "-text", "-noout", "-in"])
            .arg(&child.cert)
            .output()
            .unwrap();
        assert!(cert.status.success());
        let text = String::from_utf8(cert.stdout).unwrap();
        assert!(text.contains("DNS:api.park.test") && text.contains("DNS:api.alias.test"));
        assert!(!text.contains("DNS:park.test"));
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn helper_ports_preserve_zero_as_disabled_and_validate_low_port_conflicts() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("site");
        fs::create_dir(&project).unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let mut draft = site(&project, 18080);
        draft.apache_port = Some(80);
        draft.caddy_port = Some(81);
        draft.frankenphp_port = Some(0);
        let first = sites
            .save(&sites.list().unwrap().revision, None, draft.clone())
            .unwrap();
        let saved = &first.items[0].draft;
        assert_eq!(saved.apache_port, Some(80));
        assert_eq!(CaddyEngine::Caddy.http_port(saved), 81);
        assert_eq!(CaddyEngine::FrankenPhp.http_port(saved), 0);
        draft.http_port = 18081;
        draft.apache_port = Some(82);
        assert_eq!(
            sites.save(&first.revision, None, draft).err().unwrap().code,
            "conflict"
        );
    }

    #[test]
    fn named_sites_can_share_a_root_and_keep_identity_through_a_rename_and_removal() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("site");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("index.html"), b"real contents").unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let empty = sites.list().unwrap();
        let first = sites
            .save(&empty.revision, None, site(&project, 10080))
            .unwrap();
        assert_eq!(first.items[0].draft.apache_port, None);
        #[cfg(not(target_os = "linux"))]
        {
            let mut protected = site(&project, 10082);
            protected.apache_port = Some(80);
            assert_eq!(
                sites
                    .save(&first.revision, None, protected)
                    .err()
                    .unwrap()
                    .code,
                "port"
            );
        }
        let id = first.items[0].id.clone();
        assert_eq!(first.items[0].draft.name, "localhost");
        assert_eq!(
            sites
                .save(&first.revision, None, site(&project, 10080))
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        assert_eq!(
            sites
                .save(&empty.revision, None, site(&project, 10082))
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        let mut distinct = site(&project, 10082);
        // The previous fixture omits Caddy, persisted as port 80. On Linux
        // this is a real listener shared by both engines (Edit.vue #700).
        if cfg!(target_os = "linux") {
            assert_eq!(
                sites
                    .save(&first.revision, None, distinct.clone())
                    .err()
                    .unwrap()
                    .code,
                "conflict"
            );
            distinct.caddy_port = Some(10082);
        }
        let second = sites.save(&first.revision, None, distinct).unwrap();
        let mut renamed = site(&project, 10080);
        renamed.name = "changed.localhost".into();
        let updated = sites.save(&second.revision, Some(&id), renamed).unwrap();
        assert_eq!(updated.items[1].id, id);
        assert_eq!(updated.items[1].draft.name, "changed.localhost");
        let remaining = sites.remove(&updated.revision, &id).unwrap();
        assert_eq!(remaining.items.len(), 1);
        drop(sites);
        assert_eq!(
            Sites::open(temp.path()).unwrap().list().unwrap().items[0]
                .draft
                .http_port,
            10082
        );
        assert_eq!(
            fs::read(project.join("index.html")).unwrap(),
            b"real contents"
        );
    }

    #[test]
    fn apache_names_and_protocols_have_separate_conflict_checks_on_shared_listeners() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let certificate = root.join("test.pem");
        fs::write(&certificate, b"metadata only").unwrap();
        let sites = Sites::open(&root).unwrap();
        let mut first = site(&root, 10100);
        first.apache_port = Some(12000);
        let registered = sites
            .save(&sites.list().unwrap().revision, None, first.clone())
            .unwrap();
        let mut second = first;
        second.http_port = 10101;
        second.name = "other.localhost".into();
        assert_eq!(
            sites
                .save(&registered.revision, None, second.clone())
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        second.alias.clear();
        second.use_ssl = true;
        second.https_port = 10102;
        second.cert = certificate.clone();
        second.key = certificate;
        second.apache_port = Some(12001);
        second.apache_https_port = Some(12000);
        assert_eq!(
            sites
                .save(&registered.revision, None, second.clone())
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        second.apache_port = Some(12000);
        second.apache_https_port = Some(12001);
        assert_eq!(
            sites
                .save(&registered.revision, None, second)
                .unwrap()
                .items
                .len(),
            2
        );
    }

    #[test]
    fn legacy_rows_do_not_add_a_menu_flag_or_rewrite_registration() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let registry = home.path().join("hosts/host.json");
        let rows = serde_json::json!([
            {"id": 10, "name":"static.test", "phpBin":null},
            {"id": 11, "name":"bound.test", "phpBin":"/example/php-fpm"},
            {"id": 12, "name":"old.test", "legacyReview":true},
            {"id": 13, "name":"other.test", "type":"tomcat"}
        ]);
        fs::write(&registry, rows.to_string()).unwrap();
        let list = serde_json::to_value(sites.list().unwrap()).unwrap();
        assert!(list.get("hasLegacyWebSites").is_none());
        let mut mixed = rows;
        mixed
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"id":14,"name":"legacy.test","type":"php"}));
        let saved = mixed.to_string();
        fs::write(&registry, &saved).unwrap();
        let list = serde_json::to_value(sites.list().unwrap()).unwrap();
        assert!(list.get("hasLegacyWebSites").is_none());
        assert_eq!(fs::read_to_string(&registry).unwrap(), saved);
    }

    #[test]
    fn editing_a_legacy_record_preserves_unrelated_site_and_nested_fields() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let root = temp.path().join("hosts");
        fs::write(root.join("host.json"), serde_json::json!([
            {"id":7, "name":"old.localhost", "root":root,"port":{"nginx":18080,"apache":18380},"ssl":{"other":"keep"},"cronJobs":[{"id":"job","enabled":false}]},
            {"id":"tomcat", "type":"tomcat", "name":"java.localhost", "projectPort":3000}
        ]).to_string()).unwrap();
        let list = sites.list().unwrap();
        assert_eq!(list.items[0].id, "7");
        let changed = sites
            .save(&list.revision, Some("7"), site(temp.path(), 18081))
            .unwrap();
        assert_eq!(changed.items.len(), 1);
        let raw: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("host.json")).unwrap()).unwrap();
        assert_eq!(raw[0]["id"], 7);
        assert_eq!(raw[0]["port"]["apache"], 18380);
        assert_eq!(raw[0]["ssl"]["other"], "keep");
        assert_eq!(raw[0]["cronJobs"][0]["id"], "job");
        assert_eq!(raw[1]["projectPort"], 3000);
    }

    #[cfg(unix)]
    #[test]
    fn private_registration_refuses_a_link_even_inside_its_own_root() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let root = temp.path().join("hosts");
        let other = root.join("keep.json");
        fs::write(&other, b"[]").unwrap();
        std::os::unix::fs::symlink(&other, root.join("host.json")).unwrap();
        assert_eq!(sites.list().err().unwrap().code, "ownership");
        assert_eq!(fs::read(&other).unwrap(), b"[]");
    }
}

#[cfg(unix)]
pub use module::SiteServices;
pub use module::{HostModule, MANIFEST, SiteApply, SiteBinding, SiteProtocol};
mod module;
