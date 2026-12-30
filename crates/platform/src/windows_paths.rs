//! WindowsHelperFallback.cleanAbsPath and validateSetAutoStartArgs. This
//! code also runs in the portable policy tests, so it cannot use host Path
//! components to identify drive letters, device names or UNC shares.
pub(super) fn normalized(value: &str) -> Option<String> {
    let path = value.replace('/', "\\").to_lowercase();
    let bytes = path.as_bytes();
    let body = if let Some(unc) = path.strip_prefix(r"\\") {
        let (server, rest) = unc.split_once('\\')?;
        if server.is_empty() || server == "." || rest.starts_with('\\') || rest.is_empty() {
            return None;
        }
        unc
    } else if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && &bytes[1..3] == b":\\" {
        &path[3..]
    } else {
        return None;
    };
    if value != value.trim()
        || body
            .bytes()
            .any(|b| b < 32 || b == 127 || b"<>:\"|?*".contains(&b))
    {
        return None;
    }
    for component in body.split('\\') {
        let name = component.split('.').next()?.trim_end_matches(' ');
        if component.is_empty()
            || component.ends_with(['.', ' '])
            || matches!(name, "con" | "prn" | "aux" | "nul")
            || name
                .strip_prefix("com")
                .or_else(|| name.strip_prefix("lpt"))
                .is_some_and(|tail| {
                    matches!(
                        tail,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
        {
            return None;
        }
    }
    Some(path)
}

// The only executable accepted by the native edition is its own desktop,
// supplied by current_exe(). Its directory must also be within the data
// scope or have a managed application name, like the original local/UAC path.
pub(super) fn login_allowed(exe: &str, root: &str, system: &str) -> bool {
    let Some(path) = normalized(exe) else {
        return false;
    };
    let Some(folder) = path.strip_suffix(r"\flyenv.exe") else {
        return false;
    };
    let Some(system) = normalized(system) else {
        return false;
    };
    let Some((windows, _)) = system.rsplit_once('\\') else {
        return false;
    };
    for name in ["system32", "syswow64"] {
        if path.starts_with(&format!("{windows}\\{name}\\")) {
            return false;
        }
    }
    normalized(root).is_some_and(|root| path.starts_with(&format!("{root}\\")))
        || [r"\flyenv", r"\phpwebstudy", r"\php-web-study"]
            .iter()
            .any(|part| folder.contains(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_uses_only_the_deployed_desktop_and_data_scope() {
        let allowed = |path| login_allowed(path, r"D:\Profile", r"E:\Windows\System32");
        for path in [
            r"C:\Apps\FlyEnv Native\FlyEnv.exe",
            r"D:\Profile\FlyEnv.exe",
            r"\\server\share\PHPWebStudy\flyenv.EXE",
        ] {
            assert!(allowed(path), "{path}");
        }
        for path in [
            r"E:\Windows\sYsTeM32\FlyEnv\FlyEnv.exe",
            r"E:\Windows\SYSWOW64\FlyEnv\FlyEnv.exe",
            r"\\?\C:\FlyEnv\FlyEnv.exe",
            r"C:\FlyEnv\..\Other\FlyEnv.exe",
            r"C:\FlyEnv\nul.txt\FlyEnv.exe",
            r"D:\ProfileElsewhere\FlyEnv.exe",
            r"\FlyEnv\FlyEnv.exe",
            r"C:\FlyEnv\other.exe",
            r"C:\FlyEnv\sub.\FlyEnv.exe",
        ] {
            assert!(!allowed(path), "{path}");
        }
    }
}
