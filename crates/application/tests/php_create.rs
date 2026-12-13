//! macOS PTY, project selection and publication. The only PHP and Composer
//! commands reachable on the child process PATH are private fixture programs.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CHILD: &str = "FLYENV_TEST_PHP_CREATE";
const CREATE: &str = "php.ext.createProject";
const TEST: &str = "php_creation_checks_choices_and_publishes_only_after_pty_success";
const STAGE: &str = "flyenv-create-project";

// A PHAR is scanned as a document. Simulate its /usr/bin/env php entry point,
// a separate PHP subprocess, and the exact Composer argument boundaries.
const COMPOSER: &str = r#"#!/usr/bin/env php
# public const VERSION = '2.8.7';
set -eu
[ -t 0 ] && [ -t 1 ] || exit 71
case "$(pwd -P)" in "$HOME/sites/"*) ;; *) exit 72 ;; esac
[ "$https_proxy" = http://127.0.0.1:1 ] || exit 73
[ "$(php --fixture)" = "$RUNTIME" ] || exit 74
case "$0" in
    "$HOME/tools/composer") source=system ;;
    */flyenv-php-create-*/composer.phar) source=selected ;;
    *) exit 75 ;;
esac
printf '%s %s %s\n' "$RUNTIME" "$source" "$1" >>calls
echo "fixture $1"
case "$1" in
    self-update)
        [ "$#" = 1 ] || exit 76
        if [ -f wordpress ]; then [ -s composer.json ] || exit 77; fi
        if [ -f fail-first ]; then exit 7; fi
        if [ "$source" = selected ]; then printf '\n# self-updated\n' >> "$0"; fi
        ;;
    update)
        [ "$#" = 1 ] && [ -s composer.json ] && [ -f wordpress ] || exit 78
        /bin/mkdir wordpress-ready
        ;;
    create-project)
        [ "$#" = 5 ] && [ "$2" = --prefer-dist ] && [ "$3" = laravel/laravel ] &&
            [ "$4" = flyenv-create-project ] && [ "$5" = '12.*' ] || exit 79
        if [ -f missing ]; then exit 0; fi
        /bin/mkdir -p "$4/vendor"
        printf new > "$4/vendor/package"
        printf hidden > "$4/.hidden"
        /bin/ln -s .hidden "$4/link"
        if [ -f fail-second ]; then exit 8; fi
        if [ -f pause ]; then echo 'waiting now'; exec /bin/sleep 30; fi
        ;;
    *) exit 80 ;;
esac
"#;

fn executable(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
}

fn seed(root: &Path) {
    let php = root.join("PHP package");
    let fpm = php.join("sbin/php-fpm84");
    executable(
        &fpm,
        "#!/bin/sh\n[ \"$*\" = '-n -v' ] || exit 1\necho 'PHP 8.4.23 (fpm-fcgi)'\n",
    );
    symlink("php-fpm84", php.join("sbin/php-fpm")).unwrap();
    for (name, role) in [
        ("tools/php", "system"),
        ("PHP package/bin/php84", "selected"),
    ] {
        executable(
            &root.join(name),
            &format!(
                r#"#!/bin/sh
set -eu
export RUNTIME={role}
case "$*" in
    '-n -v') echo 'PHP 8.4.23 (cli)' ;;
    '--fixture') echo "$RUNTIME" ;;
    *) exec /bin/sh "$@" ;;
esac
"#
            ),
        );
    }
    for bin in ["tools/composer", "Composer package/bin/composer"] {
        executable(&root.join(bin), COMPOSER);
    }
    fs::create_dir(root.join("sites")).unwrap();
}

struct Fixture {
    app: AppContext,
    root: PathBuf,
    php: PathBuf,
    composer: PathBuf,
}

impl Fixture {
    fn new(root: &Path) -> Self {
        let f = Self {
            app: AppContext::open(root.join("data")).unwrap(),
            root: root.to_owned(),
            php: root.join("PHP package/bin/php84"),
            composer: root.join("Composer package/bin/composer"),
        };
        let scan = f.call(
            "application.installed",
            json!({"mode":"refresh","targets":[
                {"module":"php","dirs":[root.join("PHP package")]},
                {"module":"composer","dirs":[root.join("Composer package")]}
            ]}),
        );
        let found = |key: &str, path: &Path| {
            scan.as_array()
                .unwrap()
                .iter()
                .flat_map(|module| module["items"].as_array().unwrap())
                .any(|row| row[key] == json!(path))
        };
        assert!(
            found("phpBin", &f.php) && found("bin", &f.composer),
            "{scan}"
        );
        f
    }

    fn call(&self, route: &str, args: Value) -> Value {
        let raw = self
            .app
            .request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}"));
        serde_json::from_str(&raw).unwrap()
    }

    fn rejected(&self, args: &Value) {
        assert!(
            self.app.request(CREATE, &args.to_string()).is_err(),
            "{args}"
        );
    }

    fn site(&self, name: &str) -> PathBuf {
        let path = self.root.join("sites").join(name);
        fs::create_dir(&path).unwrap();
        assert_eq!(
            self.app.picked_creation_directory("php", &path).unwrap(),
            path
        );
        path
    }

    fn request(&self, dir: &Path) -> Value {
        json!({"dir":dir,"php":self.php,"composer":self.composer,
            "framework":"Laravel","version":"12.*","confirmed":true,
            "cols":80,"rows":24,"resumeOnly":false})
    }

    fn wait(&self, id: &Value, ready: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            let batch = self.call("terminal.read", json!({"id":id}));
            if ready(&batch) {
                return batch;
            }
            assert!(
                batch["finished"] == false && Instant::now() < until,
                "{batch}"
            );
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn run(&self, request: &Value, code: u32, publish_error: bool) {
        let opened = self.call(CREATE, request.clone());
        assert_eq!(opened["resumed"], false);
        let id = &opened["id"];
        let end = self.wait(id, |batch| batch["finished"] == true);
        assert_eq!(end["code"], code, "{end}");
        assert!(end["error"].is_null() && end["canceled"] == false, "{end}");
        assert_eq!(end["postprocessError"].is_string(), publish_error, "{end}");
        let closed = self.call("terminal.close", json!({"id":id}));
        assert_eq!(closed["postprocessError"], end["postprocessError"]);
    }

    fn combinations(&self) {
        for (php, composer) in [
            ("system", "system"),
            ("selected", "system"),
            ("system", "selected"),
            ("selected", "selected"),
        ] {
            let dir = self.site(&format!("{php} & {composer} '$HOME'"));
            fs::create_dir(dir.join("vendor")).unwrap();
            fs::write(dir.join("vendor/existing"), "keep").unwrap();
            let mut request = self.request(&dir);
            if php == "system" {
                request["php"] = json!("");
            }
            if composer == "system" {
                request["composer"] = json!("");
            }
            self.run(&request, 0, false);
            let pair = format!("{php} {composer}");
            assert_eq!(
                read(&dir, "calls"),
                format!("{pair} self-update\n{pair} create-project\n")
            );
            assert!(!dir.join(STAGE).exists());
            assert_eq!(read(&dir, "vendor/existing"), "keep");
            assert_eq!(read(&dir, "vendor/package"), "new");
            assert!(dir.join("link").is_symlink());
            assert_eq!(read(&dir, "link"), "hidden");
            let contents = read(&dir, ".env");
            let key = contents.strip_prefix("APP_DEBUG=true\nAPP_KEY=").unwrap();
            assert!(key.len() == 32 && key.bytes().all(|x| x.is_ascii_hexdigit()));
        }
    }

    fn path_to_managed_composer(&self) {
        let path = self.root.join("tools/composer");
        fs::remove_file(&path).unwrap();
        symlink(&self.composer, &path).unwrap();
        let receipt = self.composer.with_file_name(".flyenv-install.json");
        fs::write(&receipt, "{}").unwrap();
        let dir = self.site("managed on PATH");
        let mut request = self.request(&dir);
        request["composer"] = json!("");
        self.run(&request, 0, false);
        assert_eq!(
            read(&dir, "calls"),
            "selected selected self-update\nselected selected create-project\n"
        );
        assert_eq!(fs::read_to_string(&self.composer).unwrap(), COMPOSER);
        fs::remove_file(&receipt).unwrap();
        fs::remove_file(&path).unwrap();
        executable(&path, COMPOSER);
    }

    fn wordpress(&self) {
        let dir = self.site("wordpress");
        let mut req = self.request(&dir);
        req["framework"] = json!("WordPress");
        req["version"] = json!("6.*");
        fs::write(dir.join("wordpress"), "").unwrap();
        fs::write(dir.join("composer.json"), "keep").unwrap();
        self.rejected(&req);
        assert_eq!(read(&dir, "composer.json"), "keep");
        assert!(!dir.join("calls").exists());
        fs::remove_file(dir.join("composer.json")).unwrap();
        fs::write(dir.join("fail-first"), "").unwrap();
        self.run(&req, 7, false);
        assert_eq!(read(&dir, "calls"), "selected selected self-update\n");
        assert_eq!(
            serde_json::from_str::<Value>(&read(&dir, "composer.json")).unwrap(),
            json!({
                "require":{"johnpbloch/wordpress":"6.*"},
                "config":{"allow-plugins":{"johnpbloch/wordpress-core-installer":true}}
            })
        );
        fs::remove_file(dir.join("fail-first")).unwrap();
        self.run(&req, 0, false);
        assert_eq!(
            read(&dir, "calls"),
            "selected selected self-update\nselected selected self-update\nselected selected update\n"
        );
        assert!(dir.join("wordpress-ready").is_dir() && !dir.join(STAGE).exists());
    }

    fn failures(&self) {
        let dir = self.site("missing");
        fs::write(dir.join("missing"), "").unwrap();
        self.run(&self.request(&dir), 0, true);
        assert!(!dir.join(".env").exists());

        let dir = self.site("conflict");
        fs::create_dir(dir.join("vendor")).unwrap();
        fs::write(dir.join("vendor/package"), "original").unwrap();
        self.run(&self.request(&dir), 0, true);
        assert_eq!(read(&dir, "vendor/package"), "original");
        assert_eq!(read(&dir.join(STAGE), "vendor/package"), "new");

        let retry = "php.ext.retryPublication";
        let before = read(&dir, "calls");
        let request = self.request(&dir);
        let mut other = request.clone();
        other["version"] = json!("11.*");
        assert!(self.app.request(retry, &other.to_string()).is_err());
        assert!(self.app.request(retry, &request.to_string()).is_err());
        fs::remove_file(dir.join("vendor/package")).unwrap();
        assert_eq!(self.call(retry, request.clone()), true);
        assert_eq!(read(&dir, "vendor/package"), "new");
        assert_eq!(read(&dir, "calls"), before);
        assert!(!dir.join(STAGE).exists() && dir.join(".env").is_file());
        assert_eq!(self.call(retry, request), true);
        assert_eq!(read(&dir, "calls"), before);
        assert_eq!(fs::read_to_string(&self.composer).unwrap(), COMPOSER);

        let dir = self.site("substitution");
        fs::write(dir.join(".hidden"), "block").unwrap();
        self.run(&self.request(&dir), 0, true);
        fs::rename(dir.join(STAGE), dir.join("saved")).unwrap();
        fs::create_dir(dir.join(STAGE)).unwrap();
        fs::write(dir.join(STAGE).join("unrelated"), "preserve").unwrap();
        assert!(
            self.app
                .request(retry, &self.request(&dir).to_string())
                .is_err()
        );
        assert!(!dir.join("unrelated").exists());

        let dir = self.site("second failed");
        fs::write(dir.join("fail-second"), "").unwrap();
        self.run(&self.request(&dir), 8, false);
        assert_eq!(read(&dir.join(STAGE), ".hidden"), "hidden");
        assert!(!dir.join(".hidden").exists() && !dir.join(".env").exists());
    }

    fn reattach_and_cancel(&self) {
        let dir = self.site("cancel");
        fs::write(dir.join("pause"), "").unwrap();
        let mut req = self.request(&dir);
        let opened = self.call(CREATE, req.clone());
        let id = &opened["id"];
        self.wait(id, |batch| {
            batch["data"].as_str().unwrap().contains("waiting now")
        });
        req["resumeOnly"] = json!(true);
        let resumed = self.call(CREATE, req.clone());
        assert_eq!(resumed["resumed"], true);
        assert_eq!(resumed["id"], *id);
        let mut other = req.clone();
        other["version"] = json!("11.*");
        self.rejected(&other);
        assert_eq!(
            read(&dir, "calls"),
            "selected selected self-update\nselected selected create-project\n"
        );
        self.call("terminal.write", json!({"id":id,"data":"\x03"}));
        let end = self.wait(id, |batch| batch["finished"] == true);
        assert!(
            end["canceled"] == true && end["postprocessError"].is_null(),
            "{end}"
        );
        self.call("terminal.close", json!({"id":id}));
        self.rejected(&req);
        assert!(!dir.join(".env").exists() && !dir.join(".hidden").exists());
        assert_eq!(read(&dir.join(STAGE), ".hidden"), "hidden");
    }

    fn permissions(&self) {
        assert!(
            self.app
                .picked_creation_directory("php", &self.root.join("data"))
                .is_err()
        );
        self.rejected(&self.request(&self.root.join("sites")));
        let dir = self.site("denied");
        for (key, value) in [
            ("confirmed", json!(false)),
            ("version", json!("unknown")),
            ("framework", json!("Missing")),
            ("package", json!("unlisted")),
            ("php", json!(self.root.join("PHP package/sbin/php-fpm84"))),
            ("composer", json!(self.php)),
        ] {
            let mut req = self.request(&dir);
            req[key] = value;
            self.rejected(&req);
        }
        assert!(!dir.join("calls").exists());
        let req = self.request(&dir);
        symlink("missing", dir.join(STAGE)).unwrap();
        self.rejected(&req);
        assert!(dir.join(STAGE).is_symlink());
        fs::remove_file(dir.join(STAGE)).unwrap();
        fs::rename(&dir, self.root.join("old")).unwrap();
        fs::create_dir(&dir).unwrap();
        self.rejected(&req);
        assert!(!dir.join("calls").exists());

        let dir = self.site("stale");
        fs::rename(&self.composer, self.root.join("old-composer")).unwrap();
        executable(&self.composer, COMPOSER);
        self.rejected(&self.request(&dir));
        let mut php_only = self.request(&dir);
        php_only["composer"] = json!("");
        fs::rename(&self.php, self.root.join("old-php")).unwrap();
        executable(&self.php, "#!/bin/sh\necho 'PHP 8.4.23 (cli)'\n");
        self.rejected(&php_only);
        assert!(!dir.join("calls").exists());
    }
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap()
}

#[test]
fn php_creation_checks_choices_and_publishes_only_after_pty_success() {
    if let Some(value) = env::var_os(CHILD) {
        let root = Path::new(&value);
        assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("flyenv-php-create-")
        );
        assert_eq!(env::current_dir().unwrap(), root);
        for key in ["HOME", "TMPDIR", "ZDOTDIR"] {
            assert_eq!(env::var_os(key).as_deref(), Some(root.as_os_str()));
        }
        assert_eq!(
            env::var_os("PATH"),
            Some(root.join("tools").into_os_string())
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        seed(root);
        let fixture = Fixture::new(root);
        fixture.combinations();
        fixture.path_to_managed_composer();
        fixture.wordpress();
        fixture.failures();
        fixture.reattach_and_cancel();
        fixture.permissions();
        fixture.app.shutdown().unwrap();
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("flyenv-php-create-")
        .tempdir_in("/tmp")
        .unwrap();
    let root = temp.path().canonicalize().unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", TEST, "--nocapture"])
        .env_clear()
        .current_dir(&root)
        .env(CHILD, &root)
        .env("HOME", &root)
        .env("ZDOTDIR", &root)
        .env("TMPDIR", &root)
        .env("PATH", root.join("tools"))
        .env("https_proxy", "http://127.0.0.1:1")
        .env("FLYENV_POC_HOME", root.join("data"))
        .env("FLYENV_DATA_ROOT", root.join("data"))
        .status()
        .unwrap();
    assert!(status.success());
}
