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

fn from_template(site: &Site) -> Result<String> {
    let engine = crate::VhostEngine::Nginx;
    let base = &site.draft.root;
    let source = engine.generate(site, base, |ssl| {
        Ok(engine.default_template(ssl).to_owned())
    })?;
    site_config(site, &source, base, None, Some(base))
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
        let text = from_template(&site).unwrap();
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
    assert_eq!(from_template(&fake).unwrap_err().code, "rewrite");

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

#[test]
fn detect_at_creation_and_ssl_rebuild_only_without_replacing_explicit_rules() {
    let home = tempfile::tempdir().unwrap();
    let projects = home.path().canonicalize().unwrap().join("projects");
    fs::create_dir_all(projects.join("vendor/laravel")).unwrap();
    let sites = Sites::open(home.path()).unwrap();
    let added = sites
        .save(
            &sites.list().unwrap().revision,
            None,
            draft(&projects).unwrap(),
        )
        .unwrap();
    let id = &added.items[0].id;
    assert!(render(&added).contains(LARAVEL));
    assert_eq!(added.items[0].draft.root, projects);
    let mut edit = added.items[0].draft.clone();
    edit.nginx_rewrite = Some(String::new());
    let clear = sites.save(&added.revision, Some(id), edit.clone()).unwrap();
    assert!(render(&clear).contains(DEFAULT));
    edit.name = "updated.test".into();
    let renamed = sites.save(&clear.revision, Some(id), edit.clone()).unwrap();
    assert!(render(&renamed).contains(DEFAULT));
    edit.use_ssl = true;
    edit.caddy_https_port = Some(19333);
    let changed = sites
        .save(&renamed.revision, Some(id), edit.clone())
        .unwrap();
    assert_eq!(
        changed.items[0].draft.nginx_rewrite.as_deref(),
        Some(LARAVEL)
    );
    let yii = "location / {\n    try_files $uri $uri/ /index.php?$args;\n}";
    edit.use_ssl = false;
    edit.nginx_rewrite = Some(yii.into());
    let kept = sites.save(&changed.revision, Some(id), edit).unwrap();
    assert_eq!(kept.items[0].draft.nginx_rewrite.as_deref(), Some(yii));
}

#[test]
fn parked_frameworks_use_their_document_root_and_original_detection_order() {
    let home = tempfile::tempdir().unwrap();
    let parent = home.path().canonicalize().unwrap().join("projects");
    for child in [
        "wp/wp-admin",
        "wp/wp-content",
        "wp/wp-includes",
        "wp/vendor/laravel",
        "laravel/vendor/laravel",
        "laravel/vendor/yiisoft",
        "laravel/public",
        "yii/vendor/yiisoft",
        "yii/thinkphp",
        "yii/web",
        "think/thinkphp",
        "think/public",
        "top/vendor/topthink",
        "top/public",
        "partial/wp-admin",
        "partial/wp-content",
        "public/vendor/laravel",
        "web/vendor/yiisoft",
    ] {
        fs::create_dir_all(parent.join(child)).unwrap();
    }
    let sites = Sites::open(home.path()).unwrap();
    let list = sites
        .save_with_entitlement(
            &sites.list().unwrap().revision,
            None,
            draft(&parent).unwrap(),
            || Ok(true),
            true,
        )
        .unwrap();
    let catalog: Value =
        serde_json::from_str(include_str!("../../../../../contracts/php-templates.json")).unwrap();
    for (child, path, preset) in [
        ("wp", "wp", "WordPress"),
        ("laravel", "laravel/public", "Laravel"),
        ("yii", "yii/web", "Yii2"),
        ("think", "think/public", "ThinkPHP"),
        ("top", "top/public", "ThinkPHP"),
        ("partial", "partial", ""),
        ("public", "public", "Laravel"),
        ("web", "web", "Yii2"),
    ] {
        let registered = list
            .items
            .iter()
            .find(|s| s.draft.name == format!("{child}.sample.test"))
            .unwrap();
        assert_eq!(registered.draft.root, parent.join(path));
        assert_eq!(
            registered.draft.nginx_rewrite.as_deref(),
            catalog[preset]["rewrite"].as_str()
        );
    }
    assert_eq!(list.items.len(), 9);
    let original_yii = "location / {\n    try_files $uri $uri/ /index.php?$args;\n  }";
    assert_eq!(
        super::preset(original_yii),
        catalog["Yii2"]["rewrite"].as_str()
    );
    assert!(super::preset(&format!("{original_yii}\nreturn 200;")).is_none());
}

#[cfg(unix)]
#[test]
fn parked_document_root_does_not_follow_a_link_or_expose_the_framework_source() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().canonicalize().unwrap();
    let parent = dir.join("projects");
    fs::create_dir_all(parent.join("unsafe/vendor/laravel")).unwrap();
    let sites = Sites::open(&dir).unwrap();
    let before = sites.list().unwrap();
    let save = || {
        sites.save_with_entitlement(
            &before.revision,
            None,
            draft(&parent).unwrap(),
            || Ok(true),
            true,
        )
    };
    assert!(save().is_err());
    std::os::unix::fs::symlink(&dir, parent.join("unsafe/public")).unwrap();
    assert!(save().is_err());
    assert_eq!(sites.list().unwrap().revision, before.revision);
    assert!(!dir.join("certificates").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn original_site_catalog_requires_a_compiled_match_and_does_not_adopt_legacy_text() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let sites = Sites::open(&root).unwrap();
    let entries = SITE_RULES.as_ref().unwrap();
    assert_eq!(entries.len(), 36);
    assert_eq!(entries["default"], " ");
    let mut list = sites.list().unwrap();
    let mut body = draft(&root).unwrap();
    for text in entries.values() {
        body.nginx_rewrite = Some(text.clone());
        list = sites
            .save(
                &list.revision,
                list.items.first().map(|row| row.id.as_str()),
                body.clone(),
            )
            .unwrap();
        let saved = sites.list().unwrap();
        assert_eq!(saved.items[0].draft.nginx_rewrite.as_ref(), Some(text));
        let config = render(&saved);
        assert!(config.contains("phtml|phar"));
        assert!(!config.contains("location ^~ /livewire"));
        if text == " " {
            assert!(config.contains(DEFAULT));
        }
        assert!(preset(&format!("{text}\nreturn 302 /elsewhere;")).is_none());
    }
    let document = root.join("hosts/host.json");
    for nginx in [
        json!({"rewrite":entries["laravel-livewire"]}),
        json!({"rewrite":entries["laravel-livewire"],"flyenvRewritePreset":"nette"}),
        json!({"rewrite":"include something.conf;","flyenvRewritePreset":"laravel-livewire"}),
    ] {
        let old_bytes = json!([{"id":42,"name":"old.test","root":root,"nginx":nginx}]).to_string();
        fs::write(&document, &old_bytes).unwrap();
        let old = sites.list().unwrap();
        assert!(old.items[0].draft.nginx_rewrite.is_none());
        assert!(render(&old).contains(DEFAULT));
        assert!(sites.save(&old.revision, Some("42"), body.clone()).is_err());
        assert_eq!(fs::read_to_string(&document).unwrap(), old_bytes);
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires FLYENV_TEST_NGINX"]
fn all_original_site_templates_pass_nginx_syntax_on_loopback() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let bin = std::env::var_os("FLYENV_TEST_NGINX").unwrap();
    let mut config =
        "error_log stderr; pid nginx.pid; events {} http { access_log off;\n".to_owned();
    fs::create_dir(root.join("logs")).unwrap();
    for (key, rule) in SITE_RULES.as_ref().unwrap() {
        let mut draft = draft(&root).unwrap();
        draft.name = format!("{key}.test").to_ascii_lowercase();
        draft.nginx_rewrite = Some(rule.clone());
        let site = Site {
            id: key.to_owned(),
            parked_without_pair: false,
            is_top: false,
            legacy_review: false,
            draft,
        };
        config.push_str(&from_template(&site).unwrap());
    }
    config.push_str("}\n");
    fs::write(root.join("sites.conf"), config).unwrap();
    let output = std::process::Command::new(bin)
        .arg("-p")
        .arg(&root)
        .args(["-e", "stderr", "-c", "sites.conf", "-t"])
        .output()
        .unwrap();
    let trace = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{trace}");
    println!("{trace}");
}

#[cfg(target_os = "macos")]
#[test]
fn default_ports_keep_original_ipv4_listeners_only_for_their_own_protocols() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let mut site = Site {
        id: "101".into(),
        is_top: false,
        parked_without_pair: false,
        legacy_review: false,
        draft: draft(&root).unwrap(),
    };
    site.draft.http_port = 80;
    site.draft.https_port = 443;
    let http = from_template(&site)?;
    assert!(http.contains("listen 80;"));
    assert!(!http.contains("listen 443"));
    site.draft.use_ssl = true;
    site.draft.cert = root.join("site.crt");
    site.draft.key = root.join("site.key");
    fs::write(&site.draft.cert, "test cert")?;
    fs::write(&site.draft.key, "test key")?;
    let both = from_template(&site)?;
    assert!(both.contains("listen 80;"));
    assert!(both.contains("listen 443 ssl;"));
    let manual =
        "listen 127.0.0.1:80;\nlisten [::1]:443 ssl;\nlisten 80 default_server;\nlisten 18000;\n";
    assert!(site_config(&site, manual, &root, None, None)?.ends_with(manual));
    for (http, https) in [(443, 80), (81, 444), (1023, 1024), (18080, 18443)] {
        site.draft.http_port = http;
        site.draft.https_port = https;
        let rendered = from_template(&site)?;
        assert!(rendered.contains(&format!("listen 127.0.0.1:{http};")));
        assert!(rendered.contains(&format!("listen 127.0.0.1:{https} ssl;")));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn preflight_preserves_the_default_listener_address_and_family() {
    for (word, expected) in [
        ("80;", "0.0.0.0:80"),
        ("443", "0.0.0.0:443"),
        ("*:443", "0.0.0.0:443"),
        ("127.0.0.1:80;", "127.0.0.1:80"),
        ("127.0.0.2:443", "127.0.0.2:443"),
        ("[::1]:443", "[::1]:443"),
        ("[::]:80", "[::]:80"),
        ("127.0.0.1:1023;", "127.0.0.1:1023"),
        ("127.0.0.1:1024;", "127.0.0.1:1024"),
    ] {
        assert_eq!(site_endpoint(word), Some(expected.parse().unwrap()));
    }
    assert_eq!(site_endpoint("unix:/tmp/nginx.sock;"), None);
}
