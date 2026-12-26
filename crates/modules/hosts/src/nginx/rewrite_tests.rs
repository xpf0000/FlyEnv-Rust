use super::*;
use crate::{SiteDraft, Sites};
use serde_json::{Value, json};
use std::fs;

const LARAVEL: &str = "location / {\n\ttry_files $uri $uri/ /index.php$is_args$query_string;\n}";
const DEFAULT: &str = "location / { try_files $uri $uri/ =404; }";

fn draft(root: &Path) -> serde_json::Result<SiteDraft> {
    // An older client's unmodified request.
    serde_json::from_value(json!({
        "name":"sample.test","alias":"","root":root,"httpPort":18090,
        "httpsPort":0,"useSsl":false,"cert":"","key":"","phpBin":null
    }))
}

fn render(list: &SiteList) -> String {
    let sites = render_nginx(list, None, |_| {
        Err(Error::new(
            "unexpected",
            "a preset must not select a PHP runtime",
        ))
    });
    assert!(sites.warnings.is_empty(), "{:?}", sites.warnings);
    sites.text.include
}

#[test]
fn only_the_seven_original_frameworks_replace_the_default_location() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let catalog: Value =
        serde_json::from_str(include_str!("../../../../../contracts/php-templates.json")).unwrap();
    let laravel = LARAVEL;
    let wordpress = "location /\n{\n\t try_files $uri $uri/ /index.php?$args;\n}\n\nrewrite /wp-admin$ $scheme://$host$uri/ permanent;";
    let yii = "location / {\n    try_files $uri $uri/ /index.php?$args;\n}";
    let slim = "location / {\n        try_files $uri /index.php$is_args$args;\n}";
    let think = "location / {\n\tif (!-e $request_filename){\n\t\trewrite  ^(.*)$  /index.php?s=$1  last;   break;\n\t}\n}";
    let mut site = Site {
        id: "existing".into(),
        parked_without_pair: false,
        is_top: false,
        legacy_review: false,
        draft: draft(&root).unwrap(),
    };
    for (framework, subdir, rule) in [
        ("Laravel", "public", laravel),
        ("WordPress", "wordpress", wordpress),
        ("Yii2", "web", yii),
        ("CakePHP", "webroot", yii),
        ("ThinkPHP", "public", think),
        ("Symfony", "public", slim),
        ("Slim", "public", slim),
    ] {
        assert_eq!(catalog[framework]["rootSuffix"], subdir);
        assert_eq!(catalog[framework]["rewrite"], rule);
        site.draft.nginx_rewrite = Some(rule.into());
        let text =
            site_config(&site, None, None, crate::VhostEngine::Nginx.default_text()).unwrap();
        assert!(text.contains(rule));
        assert!(!text.contains(DEFAULT));
        assert_eq!(text.matches("location /").count(), 1);
        assert!(text.contains("phtml|phar"));
    }
    for name in ["ClassicPress", "CodeIgniter", "Contao"] {
        assert!(catalog[name].get("rewrite").is_none());
        assert!(catalog[name].get("rootSuffix").is_none());
    }
}

#[test]
fn reopen_rename_old_client_and_explicit_clear_keep_the_site_identity() {
    let temp = tempfile::tempdir().unwrap();
    let sites = Sites::open(temp.path()).unwrap();
    let mut project = draft(temp.path()).unwrap();
    project.nginx_rewrite = Some(LARAVEL.into());
    let list = sites
        .save(&sites.list().unwrap().revision, None, project)
        .unwrap();
    let id = &list.items[0].id;
    let payload = serde_json::to_value(&list).unwrap();
    assert_eq!(payload["items"][0]["nginxRewrite"], LARAVEL);
    drop(sites);
    let sites = Sites::open(temp.path()).unwrap();
    let reopened = sites.list().unwrap();
    assert_eq!(&reopened.items[0].id, id);
    assert!(render(&reopened).contains(LARAVEL));
    let mut edit = draft(temp.path()).unwrap();
    edit.name = "changed.test".into();
    let renamed = sites
        .save(&reopened.revision, Some(id), edit.clone())
        .unwrap();
    assert!(render(&renamed).contains(LARAVEL));
    let stored: Value =
        serde_json::from_slice(&fs::read(temp.path().join("hosts/host.json")).unwrap()).unwrap();
    assert_eq!(stored[0]["nginx"]["rewrite"], LARAVEL);
    edit.nginx_rewrite = Some(String::new());
    let cleared = sites.save(&renamed.revision, Some(id), edit).unwrap();
    assert!(render(&cleared).contains(DEFAULT));
    assert!(
        serde_json::to_value(&cleared).unwrap()["items"][0]
            .get("nginxRewrite")
            .is_none()
    );
}

#[test]
fn reject_unlisted_directives_on_save_and_direct_render_preserving_custom_legacy_data() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let sites = Sites::open(&root).unwrap();
    let empty = sites.list().unwrap();
    let mut invalid = draft(&root).unwrap();
    let injected = format!("{LARAVEL}\ninclude unexpected.conf;");
    invalid.nginx_rewrite = Some(injected.clone());
    assert_eq!(
        sites
            .save(&empty.revision, None, invalid.clone())
            .err()
            .unwrap()
            .code,
        "rewrite"
    );
    assert!(sites.list().unwrap().items.is_empty());
    let fake = Site {
        id: "direct".into(),
        parked_without_pair: false,
        is_top: false,
        legacy_review: false,
        draft: invalid,
    };
    assert_eq!(
        site_config(&fake, None, None, crate::VhostEngine::Nginx.default_text())
            .unwrap_err()
            .code,
        "rewrite"
    );

    let document = root.join("hosts/host.json");
    for nginx in [
        json!({"rewrite":injected,"other":{"keep":true}}),
        json!({"rewrite":["untouched"]}),
        json!("legacy"),
    ] {
        fs::write(
            &document,
            json!([{"id":42,"name":"old.test","root":root,"nginx":nginx}]).to_string(),
        )
        .unwrap();
        let old = sites.list().unwrap();
        assert!(old.items[0].draft.nginx_rewrite.is_none());
        assert!(!render(&old).contains("unexpected.conf"));
        let saved = sites
            .save(&old.revision, Some("42"), draft(&root).unwrap())
            .unwrap();
        assert!(render(&saved).contains(DEFAULT));
        let mut replaced = draft(&root).unwrap();
        replaced.nginx_rewrite = Some(LARAVEL.into());
        assert_eq!(
            sites
                .save(&saved.revision, Some("42"), replaced)
                .err()
                .unwrap()
                .code,
            "conflict"
        );
        let raw: Value = serde_json::from_slice(&fs::read(&document).unwrap()).unwrap();
        assert_eq!(raw[0]["nginx"], nginx);
    }
}
