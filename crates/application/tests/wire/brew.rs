use flyenv_core::package_manager::catalog::upgrade::{
    Catalog, Failure, Identity, LinkConflict, Preview, Selection, ServiceTarget, Snapshot,
    UpdatesRequest,
};
use flyenv_core::package_manager::homebrew::upgrade::{
    Cancel, CleanupRequest, RelatedInstall, Session, UpgradeRequest,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) fn samples(common: &mut BTreeMap<&str, Value>) {
    let identity = Identity {
        bin: "/prefix/bin/brew".into(),
        prefix: "/prefix".into(),
        cellar: "/prefix/Cellar".into(),
        arch: "arm64".into(),
    };
    let conflict = LinkConflict {
        formula: "homebrew/core/mysql".into(),
        version: "9.6.0".into(),
    };
    common.insert("BrewLinkConflict", json!([conflict]));
    let row = Snapshot {
        conflicts: vec![conflict],
        identity: identity.clone(),
        formula: "homebrew/core/php".into(),
        tap: "homebrew/core".into(),
        installed_versions: vec!["8.3".into()],
        available_version: "8.4".into(),
        kegs: vec![identity.cellar.join("php/8.3")],
        affected_racks: vec![identity.cellar.join("php")],
        pinned: false,
        outdated: true,
        eligible: true,
        reason: None,
        fingerprint: "digest".into(),
    };
    let target = ServiceTarget {
        module: "php".into(),
        bin: row.kegs[0].join("sbin/php-fpm"),
        version: "8.3".into(),
        pid: 42,
        generation: 1,
    };
    let failure = Failure {
        formula: "homebrew/core/php@8.2".into(),
        error: "timeout".into(),
    };
    let selection = Selection {
        related_bin: None,
        manager_path: identity.bin.clone(),
        name: "php".into(),
        version: "8.4".into(),
        fingerprint: row.fingerprint.clone(),
    };
    let session = Session {
        key: "request".into(),
        confirmed: true,
        resume_only: false,
        cols: 80,
        rows: 24,
    };
    common.insert("BrewSelection", json!([selection]));
    common.insert(
        "RelatedRemoval",
        json!([flyenv_module_api::package_catalog::related::Removal {
            bin: target.bin.clone(),
            manager_path: identity.bin.clone(),
            source: flyenv_module_api::package_catalog::PackageSource::Brew,
            name: "shivammathur/extensions/xdebug@8.3".into(),
            confirmed: true,
            revision: "files".into(),
        }]),
    );
    common.insert("BrewSession", json!([session]));
    common.insert(
        "BrewSetupRequest",
        json!([
            flyenv_core::package_manager::homebrew::setup::SetupRequest {
                session: session.clone(),
                chinese: true
            }
        ]),
    );
    common.insert(
        "RelatedInstall",
        json!([RelatedInstall {
            session: session.clone(),
            bin: target.bin.clone(),
            manager_path: identity.bin.clone(),
            source: flyenv_module_api::package_catalog::PackageSource::Brew,
            name: "shivammathur/extensions/xdebug@8.3".into(),
        }]),
    );
    common.insert(
        "BrewCancel",
        json!([Cancel {
            key: session.key.clone()
        }]),
    );
    common.insert(
        "BrewUpgradeRequest",
        json!([UpgradeRequest {
            session: session.clone(),
            preview_id: "preview".into(),
            keep_old_versions: true,
            unlink_conflicts: true
        }]),
    );
    common.insert(
        "BrewCleanupRequest",
        json!([CleanupRequest { session, selection }]),
    );
    common.insert("BrewIdentity", json!([identity]));
    common.insert(
        "BrewFormulaSnapshot",
        json!([
            row,
            Snapshot {
                conflicts: vec![],
                eligible: false,
                pinned: true,
                reason: Some("pinned".into()),
                ..row.clone()
            }
        ]),
    );
    common.insert("BrewUpgradeFailure", json!([failure]));
    common.insert(
        "BrewUpgradeCatalog",
        json!([Catalog {
            rows: vec![row.clone()],
            failures: vec![failure]
        }]),
    );
    common.insert(
        "BrewUpdatesRequest",
        json!([UpdatesRequest {
            related_bin: Some(target.bin.clone()),
            manager_path: identity.bin,
            names: vec!["php".into()]
        }]),
    );
    common.insert("BrewServiceTarget", json!([target]));
    common.insert(
        "BrewUpgradePreview",
        json!([Preview {
            preview_id: "preview".into(),
            module: "php".into(),
            snapshot: row,
            targets: vec![target]
        }]),
    );
}
