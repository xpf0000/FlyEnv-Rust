// Only the local fixture produced by run.py is trusted.
mod archive;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, time::Duration};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn read(path: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn download(id: &str, version: &str) -> Result<String> {
    let trust = read("trust.json")?;
    let port = trust["port"].as_u64().ok_or("port")?;
    let url = format!("http://127.0.0.1:{port}/{id}-{version}.flyenv-plugin");
    let config = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(8)))
        .build();
    let mut response = ureq::Agent::new_with_config(config).get(url).call()?;
    if response.status() != 200 {
        return Err("HTTP".into());
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_vec()?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    if trust[version] != hash {
        return Err("checksum".into());
    }
    let stage = tempfile::tempdir_in(".")?;
    let package = archive::extract(&bytes, stage.path()).map_err(|e| format!("{e:?}"))?;
    let manifest: Value = serde_json::from_slice(&fs::read(package.join("plugin.json"))?)?;
    if manifest
        != json!({"id":id,"version":version,"api":1,"platform":"darwin-arm64",
        "render":"render/index.js","fork":format!("fork/{id}.plugin")})
    {
        return Err("manifest".into());
    }
    let worker = package.join(format!("fork/{id}.plugin"));
    fs::set_permissions(&worker, fs::Permissions::from_mode(0o700))?;
    let script = fs::read(package.join("render/index.js"))?;
    let dest = format!("plugins/{id}/{version}");
    fs::create_dir_all(format!("plugins/{id}"))?;
    fs::rename(package, &dest)?;
    if let Err(e) = fs::write(format!("chunks/{hash}.js"), script) {
        fs::remove_dir_all(dest)?;
        return Err(e.into());
    }
    Ok(hash)
}

fn discard(id: &str, item: &Value) -> Result<()> {
    let Some(version) = item["activeVersion"].as_str() else {
        return Ok(());
    };
    let hash = item["hash"].as_str().ok_or("hash")?;
    if !matches!(version, "1.0.0" | "2.0.0")
        || hash.len() != 64
        || !hash.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err("invalid state".into());
    }
    fs::remove_file(format!("chunks/{hash}.js"))?;
    fs::remove_dir_all(format!("plugins/{id}/{version}"))?;
    Ok(())
}

fn main() -> Result<()> {
    env::set_current_dir(env::current_exe()?.parent().ok_or("root")?)?;
    let id = match env::args().nth(1).as_deref() {
        Some("counter") => "counter",
        Some("command-shortcuts") => "command-shortcuts",
        _ => return Err("unknown probe".into()),
    };
    let state = Path::new("plugins.json");
    let old = if state.exists() {
        read("plugins.json")?[id].clone()
    } else {
        Value::Null
    };
    let args: Vec<_> = env::args().collect();
    let action = args.get(2).ok_or("action")?.as_str();
    let version = if old.is_null() {
        "1.0.0"
    } else if old["activeVersion"] == "1.0.0" {
        "2.0.0"
    } else {
        ""
    };
    match action {
        "status" => println!("{old}"),
        "prepare" if !version.is_empty() => {
            let hash = download(id, version)?;
            let next = json!({"activeVersion":version,"hash":hash,"enabled":true});
            println!("{next}");
        }
        "abort" | "commit" if !version.is_empty() => {
            let hash = args.get(3).ok_or("missing digest")?;
            if read("trust.json")?[version].as_str() != Some(hash.as_str()) {
                return Err("digest".into());
            }
            let next = json!({"activeVersion":version,"hash":hash,"enabled":true});
            if action == "abort" {
                return discard(id, &next);
            }
            let mut tmp = tempfile::NamedTempFile::new_in(".")?;
            serde_json::to_writer(&mut tmp, &json!({(id):next}))?;
            tmp.persist(state)?;
            if let Err(err) = discard(id, &old) {
                eprintln!("committed; cleanup failed: {err}")
            }
        }
        "remove" if !old.is_null() => {
            fs::remove_file(state)?;
            discard(id, &old)?;
            fs::remove_dir(format!("plugins/{id}"))?;
        }
        _ => return Err("invalid transition".into()),
    }
    Ok(())
}
