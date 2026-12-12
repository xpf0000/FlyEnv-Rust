use std::path::PathBuf;

pub fn macos_default_root(home: &std::path::Path) -> PathBuf {
    home.join("Library/Application Support/FlyEnv-Native-PoC")
}

pub fn data_dir() -> Result<PathBuf, String> {
    if let Some(root) = std::env::var_os("FLYENV_POC_HOME") {
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err("FLYENV_POC_HOME must be absolute".into());
        }
        return Ok(root);
    }
    #[cfg(target_os = "macos")]
    return std::env::var_os("HOME")
        .map(|home| macos_default_root(std::path::Path::new(&home)))
        .ok_or_else(|| "Missing user data directory".to_string());
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    #[cfg(not(target_os = "macos"))]
    base.map(|base| base.join("FlyEnv-Native-PoC"))
        .ok_or_else(|| "Missing user data directory".to_string())
}
