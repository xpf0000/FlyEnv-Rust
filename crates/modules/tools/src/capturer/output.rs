use super::*;
use std::collections::HashSet;
use std::ffi::{CStr, CString, c_char};
use std::fs;

fn publish(path: &Path, png: &[u8], replace: bool) -> Result<Value> {
    let mut file =
        tempfile::NamedTempFile::new_in(path.parent().ok_or_else(|| problem("Invalid PNG path"))?)?;
    file.write_all(png)?;
    file.as_file().sync_all()?;
    if replace {
        file.persist(path).map_err(|e| e.error)?;
    } else {
        file.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(json!({"path":path}))
}

fn save(data: &Value, png: &[u8]) -> Result<Value> {
    if let Some(selected) = data["selected"].as_str() {
        return publish(Path::new(selected), png, true);
    }
    let fallback = format!("flyenv-capturer-{}.png", data["timestamp"]);
    let dir = Path::new(data["dir"].as_str().unwrap_or_default());
    if !dir.is_absolute() || fs::create_dir_all(dir).is_err() {
        return Ok(json!({"name":fallback}));
    }
    let rule = data["name"].as_str().unwrap_or_default().trim();
    if rule.contains(['/', '\\', '\0']) {
        return Err(problem("Invalid PNG filename"));
    }
    let mut name = if rule.is_empty() {
        fallback
    } else {
        format!("{rule}.png")
            .replace("{timestamp}", &data["timestamp"].to_string())
            .replace("{datetime}", data["datetime"].as_str().unwrap_or_default())
            .replace("{uuid}", data["uuid"].as_str().unwrap_or_default())
    };
    if name.contains("{index}") {
        let mut files = HashSet::new();
        let mut index = 1;
        for entry in fs::read_dir(dir)? {
            let item = entry?.file_name().to_string_lossy().to_lowercase();
            if item.ends_with(".png") {
                index += 1;
                files.insert(item);
            }
        }
        loop {
            let next = name.replace("{index}", &index.to_string());
            if !files.contains(&next.to_lowercase()) {
                name = next;
                break;
            }
            index += 1;
        }
    }
    let target = dir.join(&name);
    if target.is_symlink() || target.try_exists()? {
        return Ok(json!({"name":name,"dir":dir}));
    }
    publish(&target, png, false)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn FlyWritePNG(input: *const c_char, ptr: *const u8, len: usize) -> *mut c_char {
    // SAFETY: Output.m holds the UTF-8 request and PNG NSData for the synchronous call.
    let (request, png) = unsafe {
        (
            CStr::from_ptr(input).to_bytes(),
            std::slice::from_raw_parts(ptr, len),
        )
    };
    let reply = serde_json::from_slice(request)
        .map_err(problem)
        .and_then(|data| save(&data, png))
        .unwrap_or_else(|e| json!({"error":e.message}));
    CString::new(reply.to_string())
        .unwrap_or_default()
        .into_raw()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn FlyFreePNG(ptr: *mut c_char) {
    // SAFETY: Output.m passes the owned FlyWritePNG return exactly once.
    unsafe { drop(CString::from_raw(ptr)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_rules() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("2-2-X-X-42-T.PNG"), "keep").unwrap();
        let mut request = json!({"dir":dir,"name":" {index}-{index}-{uuid}-{uuid}-{timestamp}-{datetime} ","timestamp":42,"uuid":"x","datetime":"T"});
        let output = save(&request, b"new").unwrap();
        assert_eq!(output["path"], json!(dir.join("3-3-x-x-42-T.png")));
        request["name"] = json!("");
        let path = dir.join("flyenv-capturer-42.png");
        assert_eq!(save(&request, b"first").unwrap()["path"], json!(path));
        assert_eq!(
            save(&request, b"second").unwrap()["name"],
            "flyenv-capturer-42.png"
        );
        assert_eq!(fs::read(&path).unwrap(), b"first");
        request["name"] = json!("../escape");
        assert!(save(&request, b"bad").is_err());
        request["dir"] = json!(path);
        assert_eq!(
            save(&request, b"other").unwrap()["name"],
            "flyenv-capturer-42.png"
        );
    }
}
