//! Private site definitions and web-server configuration inputs.
mod nginx;
mod store;
mod system_hosts;
pub use nginx::{VirtualHosts, render_nginx};
pub use store::{Site, SiteDraft, SiteList, Sites};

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
            use_ssl: false,
            cert: Default::default(),
            key: Default::default(),
            php_bin: None,
        }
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
        let second = sites
            .save(&first.revision, None, site(&project, 10082))
            .unwrap();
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

pub use module::{HostModule, MANIFEST};
mod module;
