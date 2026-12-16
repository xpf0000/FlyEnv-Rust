//! Exercise the parent against real isolated macOS pipes and exit status.
//! The fixture cannot import or run package code.
use super::*;
use serde_json::json;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::thread;
use std::time::Instant;

const CHILD: &str = r#"#!/usr/bin/python3 -I
import json, os, sys, time
from pathlib import Path
def send(msg):
    print(json.dumps(msg), flush=True)
def wait(name):
    for _ in range(2000):
        if not (root / name).exists():
            break
        time.sleep(.005)
for line in sys.stdin:
    req = json.loads(line)
    op = req['method']
    ident = req['id']
    if op == 'initialize':
        root = Path(req['args']['dataRoot'])
        with (root / 'starts').open('a') as f:
            f.write(str(os.getpid())+'\n')
        send({'id':ident+121,'result':True})
        wait('init-block')
        if (root / 'init-fail').exists():
            send({'id':ident,'error':'private detail'})
            continue
        reply = True
    elif op == 'close':
        (root / 'closing').touch()
        send({'id':ident,'result':True})
        wait('exit-block')
        break
    elif op == 'universe':
        reply = {'outcome':'success','data':{'metadata':'x' * (1024*1024+32)}}
    elif op == 'crash':
        os._exit(1)
    elif op == 'hang':
        (root / 'hung').touch()
        time.sleep(10)
        break
    elif op == 'delay':
        delayed = ident
        (root / 'waiting').touch()
        continue
    elif op == 'resume':
        send({'id':ident,'result':'second'})
        send({'id':delayed,'result':'first'})
        continue
    else:
        (root / 'sent').touch()
        reply = req['args']
    send({'id':ident,'result':reply})
"#;

fn sample(root: &Path) -> Installation {
    Installation {
        plugin_id: "sample".into(),
        module_id: "sample".into(),
        data_root: root.to_owned(),
        install_generation: "one".into(),
    }
}
fn fixture(dir: &Path) -> Result<Registry> {
    let binary = dir.join("test-worker");
    fs::write(&binary, CHILD)?;
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700))?;
    let registry = Registry::new(binary);
    registry.register(sample(&dir.join("data")))?;
    Ok(registry)
}
fn wait(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !path.is_file() {
        assert!(Instant::now() < deadline, "{path:?}");
        thread::sleep(Duration::from_millis(5));
    }
}
fn send(r: &Registry, method: &str, token: Option<&Descriptor>) -> Result<Value> {
    r.dispatch("sample", method, json!([123]), token, || Ok(()))
}

#[test]
fn first_calls_share_ready_and_final_authorization_is_checked() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("data");
    let r = fixture(tmp.path())?;
    fs::create_dir(&root)?;
    fs::write(root.join("init-block"), "")?;
    let token = thread::scope(|s| -> Result<Descriptor> {
        let mcp = s.spawn(|| r.capture("sample"));
        let ui = s.spawn(|| send(&r, "read", None));
        wait(&root.join("starts"));
        assert!(!mcp.is_finished());
        assert!(!ui.is_finished());
        fs::remove_file(root.join("init-block"))?;
        let d = mcp.join().unwrap()?;
        assert_eq!(ui.join().unwrap()?, json!([123]));
        Ok(d)
    })?;
    assert_eq!(fs::read_to_string(root.join("starts"))?.lines().count(), 1);
    assert_eq!(token.installation.data_root, root.canonicalize()?);
    fs::remove_file(root.join("sent"))?;
    let failure = r.dispatch("sample", "write", json!([]), Some(&token), || {
        Err(fault("tool_disabled"))
    });
    assert_eq!(failure.unwrap_err().code, "tool_disabled");
    for method in [
        "close",
        "initialize",
        "init",
        "constructor",
        "prototype",
        "bad-name",
        "_private",
        "",
    ] {
        assert!(send(&r, method, None).is_err());
    }
    assert!(
        r.dispatch(
            "sample",
            "read",
            json!(["x".repeat(1024 * 1024)]),
            None,
            || Ok(())
        )
        .is_err()
    );
    assert!(!root.join("sent").exists());
    assert!(r.unregister("sample", "one").is_err());
    r.close_all()?;
    assert!(r.capture("sample").is_err());
    assert!(r.reopen("sample", "one").is_err());
    Ok(())
}

#[test]
fn closing_blocks_aliases_and_rollback_requires_actual_exit() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("data");
    let r = fixture(tmp.path())?;
    let old = r.capture("sample")?;
    let alias = tmp.path().join("alias");
    symlink(&root, &alias)?;
    let mut next = sample(&alias);
    next.install_generation = "two".to_owned();
    let mut other = next.clone();
    other.module_id = "alias".to_owned();
    other.plugin_id = "alias".to_owned();
    r.register(other)?;
    fs::write(root.join("exit-block"), "")?;
    thread::scope(|s| -> Result<()> {
        let closing = s.spawn(|| r.close("sample"));
        wait(&root.join("closing"));
        let repeated = s.spawn(|| r.close("sample"));
        assert!(!closing.is_finished());
        assert!(r.capture("alias").is_err());
        assert!(r.capture("sample").is_err());
        assert!(r.reopen("sample", "one").is_err());
        assert!(r.register(next.clone()).is_err());
        fs::remove_file(root.join("exit-block"))?;
        closing.join().unwrap()?;
        repeated.join().unwrap()?;
        Ok(())
    })?;
    assert!(r.reopen("sample", "two").is_err());
    r.reopen("sample", "one")?;
    assert_ne!(r.capture("sample")?, old);
    assert_eq!(
        send(&r, "write", Some(&old)).unwrap_err().code,
        "plugin_stale_generation"
    );
    assert!(!root.join("sent").exists());
    r.close("sample")?;
    r.register(next)?;
    assert_eq!(
        r.capture("sample")?.installation.data_root,
        old.installation.data_root
    );
    r.close("sample")?;
    assert!(r.unregister("sample", "one").is_err());
    r.unregister("sample", "two")?;
    assert!(r.capture("sample").is_err());
    r.close_all()
}

#[test]
fn failed_initialization_is_private_and_awaits_cleanup() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("data");
    let r = fixture(tmp.path())?;
    fs::create_dir(&root)?;
    fs::write(root.join("init-fail"), "")?;
    let error = r.capture("sample").unwrap_err();
    assert_eq!(error.code, "plugin_initialization_failed");
    assert!(!error.message.contains("private"));
    assert!(root.join("closing").exists());
    fs::remove_file(root.join("init-fail"))?;
    assert_eq!(send(&r, "read", None)?, json!([123]));
    r.close_all()
}

#[test]
fn out_of_order_replies_do_not_cross_requests() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let r = fixture(tmp.path())?;
    thread::scope(|s| -> Result<()> {
        let first = s.spawn(|| send(&r, "delay", None));
        wait(&tmp.path().join("data/waiting"));
        assert_eq!(send(&r, "resume", None)?, "second");
        assert_eq!(first.join().unwrap()?, "first");
        Ok(())
    })?;
    r.close_all()
}

#[test]
fn forced_and_unexpected_exits_settle_once_without_replay() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("data");
    let mut r = fixture(tmp.path())?;
    r.close_timeout = Duration::from_millis(250);
    let before = r.capture("sample")?;
    assert_eq!(send(&r, "crash", None)?["outcome"], "unknown");
    thread::scope(|s| -> Result<()> {
        let hung = s.spawn(|| send(&r, "hang", None));
        wait(&root.join("hung"));
        r.close("sample")?;
        assert_eq!(hung.join().unwrap()?["error_code"], "plugin_result_unknown");
        Ok(())
    })?;
    assert_eq!(fs::read_to_string(root.join("starts"))?.lines().count(), 2);
    r.reopen("sample", "one")?;
    assert!(send(&r, "write", Some(&before)).is_err());
    assert!(!root.join("sent").exists());
    r.close_all()
}

#[test]
fn close_during_realpath_rejects_opening_before_spawn() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let r = fixture(tmp.path())?;
    let pending = Arc::new(OnceLock::new());
    let install = {
        let mut state = lock(&r.state)?;
        let entry = state.active("sample")?;
        entry.opening = Some(Arc::clone(&pending));
        entry.installation.clone()
    };
    thread::scope(|s| -> Result<()> {
        let close = s.spawn(|| r.close("sample"));
        let deadline = Instant::now() + Duration::from_secs(2);
        while !lock(&r.state)?.entries["sample"].gated {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(!close.is_finished());
        assert!(
            matches!(pending.get_or_init(||r.start(install)),Err(e) if e.code=="plugin_closed_or_stopping")
        );
        close.join().unwrap()
    })?;
    assert!(!tmp.path().join("data/starts").exists());
    r.reopen("sample", "one")?;
    r.close_all()
}

#[test]
fn shutdown_while_initializing_never_exposes_the_owner() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("data");
    let r = fixture(tmp.path())?;
    fs::create_dir(&root)?;
    fs::write(root.join("init-block"), "")?;
    thread::scope(|s| -> Result<()> {
        let capture = s.spawn(|| r.capture("sample"));
        wait(&root.join("starts"));
        let shutdown = s.spawn(|| r.close_all());
        let deadline = Instant::now() + Duration::from_secs(2);
        while !lock(&r.state)?.closing {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(send(&r, "write", None).is_err());
        fs::remove_file(root.join("init-block"))?;
        assert!(capture.join().unwrap().is_err());
        shutdown.join().unwrap()
    })?;
    assert!(root.join("closing").exists());
    assert!(!root.join("sent").exists());
    Ok(())
}

#[test]
#[ignore = "set FLYENV_TEST_WORKER_BIN to a locally built native plugin worker"]
fn native_memory_worker_holds_root_until_exit_and_rejects_stale_capture() -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let binary = PathBuf::from(std::env::var_os("FLYENV_TEST_WORKER_BIN").unwrap());
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("plugin-data/ai-memory");
    let module = "ai-memory";
    let install = Installation {
        module_id: module.into(),
        plugin_id: module.into(),
        ..sample(&root)
    };
    let ui = Registry::beneath(binary.clone(), tmp.path().canonicalize()?);
    ui.register(install.clone())?;
    let old = ui.capture(module)?;
    let info = ui.dispatch(module, "runtimeInfo", json!([]), Some(&old), || Ok(()))?;
    assert_eq!(
        info,
        json!({"outcome":"success","data":{"dataRoot":root.canonicalize()?}})
    );
    assert_eq!(root.metadata()?.mode() & 0o777, 0o700);
    let path = root.join(".flyenv-owner.lock");
    let lock = path.metadata()?;
    assert_eq!(lock.mode() & 0o777, 0o600);
    let second = Registry::new(binary);
    let alias = tmp.path().join("alias");
    symlink(&root, &alias)?;
    second.register(Installation {
        data_root: alias,
        install_generation: "two".into(),
        ..install
    })?;
    assert_eq!(
        second.capture(module).unwrap_err().code,
        "plugin_initialization_failed"
    );
    ui.close_all()?;
    let fresh = second.capture(module)?;
    assert_eq!(old.installation.data_root, fresh.installation.data_root);
    assert_ne!(old.worker_generation, fresh.worker_generation);
    assert_eq!(
        second
            .dispatch(module, "runtimeInfo", json!([]), Some(&old), || panic!(
                "stale approval"
            ))
            .unwrap_err()
            .code,
        "plugin_stale_generation"
    );
    assert_eq!(
        second.dispatch(module, "runtimeInfo", json!([]), Some(&fresh), || Ok(()))?,
        info
    );
    second.close_all()?;
    assert_eq!(lock.ino(), path.metadata()?.ino());
    Ok(())
}

#[test]
fn universe_replies_can_exceed_the_request_limit_without_losing_owner() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let r = fixture(tmp.path())?;
    let capture = r.capture("sample")?;
    let reply = send(&r, "universe", Some(&capture))?;
    assert_eq!(reply["outcome"], "success");
    assert_eq!(
        reply["data"]["metadata"].as_str().unwrap().len(),
        1024 * 1024 + 32
    );
    assert_eq!(send(&r, "read", Some(&capture))?, json!([123]));
    assert_eq!(r.capture("sample")?, capture);
    r.close_all()
}

#[test]
fn pinned_root_rejects_aliases_and_replaced_directories_before_any_side_effect() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path().canonicalize()?;
    let app = dir.join("app");
    let other = dir.join("other");
    fs::create_dir(&app)?;
    fs::create_dir(&other)?;
    let binary = dir.join("worker");
    fs::write(&binary, CHILD)?;
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700))?;
    let r = Registry::beneath(binary, app.clone());
    assert!(r.register(sample(&other)).is_err());
    let data = app.join("plugin-data");
    let target = data.join("sample");
    r.register(sample(&target))?;
    symlink(&other, &data)?;
    assert!(r.capture("sample").is_err());
    assert!(fs::read_dir(&other)?.next().is_none());
    fs::remove_file(&data)?;
    fs::create_dir(&data)?;
    symlink(&other, &target)?;
    assert!(r.capture("sample").is_err());
    assert!(fs::read_dir(&other)?.next().is_none());
    fs::remove_file(&target)?;
    fs::rename(&app, dir.join("original"))?;
    fs::create_dir(&app)?;
    assert!(r.capture("sample").is_err());
    assert!(fs::read_dir(&app)?.next().is_none());
    r.close_all()
}
