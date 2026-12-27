use flyenv_hosts::{HostModule, Site};
use flyenv_mkcert::Site as Target;
use flyenv_shared::{Error, Result};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

pub(super) fn target(root: &Path, site: &Site) -> Target {
    let draft = &site.draft;
    let id = &site.id;
    let dir = root.join("CA").join(id);
    let output = |path: &Path, extension: &str| {
        if path.as_os_str().is_empty() || draft.auto_ssl == Some(true) {
            dir.join(format!("CA-{id}.{extension}"))
        } else {
            path.to_owned()
        }
    };
    let mut domains: Vec<_> = draft.names().map(str::to_owned).collect();
    domains.sort();
    domains.dedup();
    let mut input = DefaultHasher::new();
    (
        id,
        &draft.name,
        &domains,
        draft.use_ssl,
        draft.auto_ssl,
        &draft.cert,
        &draft.key,
    )
        .hash(&mut input);
    Target {
        revision: format!("{:016x}", input.finish()),
        id: id.clone(),
        name: draft.name.clone(),
        domains,
        cert: output(&draft.cert, "crt"),
        key: output(&draft.key, "key"),
    }
}

pub(super) fn enable(root: &Path, hosts: &HostModule, expected: &Target) -> Result<()> {
    let latest = hosts.sites()?;
    let conflict = || Error::new("conflict", "Site changed since signing");
    let row = latest
        .items
        .into_iter()
        .find(|row| row.id == expected.id)
        .ok_or_else(conflict)?;
    let current = target(root, &row);
    if current.revision != expected.revision
        || current.name != expected.name
        || current.domains != expected.domains
        || current.cert != expected.cert
        || current.key != expected.key
    {
        return Err(conflict());
    }
    let mut draft = row.draft;
    if draft.use_ssl
        && draft.auto_ssl != Some(true)
        && draft.cert == current.cert
        && draft.key == current.key
    {
        return Ok(());
    }
    draft.use_ssl = true;
    draft.auto_ssl = Some(false);
    draft.cert = current.cert;
    draft.key = current.key;
    let saved = hosts.save_site(&latest.revision, Some(&current.id), draft)?;
    if let Some(message) = saved.apply_error {
        return Err(Error::new("apply", message));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_hosts::Sites;
    use std::{fs, sync::Arc};

    #[test]
    fn stale_confirmation_preserves_new_auto_ssl_and_paths() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let sites = Arc::new(Sites::open(&root).unwrap());
        let hosts = HostModule::new(sites, Arc::new(|_| panic!("No apply for a stale site")));
        let file = root.join("hosts/host.json");
        let mut original = serde_json::json!([{"id":1,"name":"shop.test","alias":"cdn.test, shop.test; cdn.test",
            "useSSL":false,"autoSSL":false,"ssl":{},"root":root,"port":{"nginx":18101,"nginx_ssl":18443}}]);
        fs::write(&file, original.to_string()).unwrap();
        let snapshot = target(&root, &hosts.sites().unwrap().items[0]);
        assert_eq!(snapshot.domains, ["cdn.test", "shop.test"]);
        assert_eq!(snapshot.cert, root.join("CA/1/CA-1.crt"));
        for change in [
            serde_json::json!({"autoSSL":true}),
            serde_json::json!({"alias":"other.test"}),
            serde_json::json!({"ssl":{"cert":snapshot.cert}}),
            serde_json::json!({"id":2}),
        ] {
            let mut latest = original.clone();
            latest[0]
                .as_object_mut()
                .unwrap()
                .extend(change.as_object().unwrap().clone());
            fs::write(&file, latest.to_string()).unwrap();
            let error = enable(&root, &hosts, &snapshot).unwrap_err();
            assert!(error.message.contains("changed"));
            assert_eq!(fs::read_to_string(&file).unwrap(), latest.to_string());
        }
        original[0]["autoSSL"] = true.into();
        original[0]["ssl"] =
            serde_json::json!({"cert":"/private/previous.crt","key":"/private/previous.key"});
        fs::write(&file, original.to_string()).unwrap();
        let automatic = target(&root, &hosts.sites().unwrap().items[0]);
        assert_eq!(automatic.cert, snapshot.cert);
        assert_ne!(automatic.revision, snapshot.revision);
    }
}
