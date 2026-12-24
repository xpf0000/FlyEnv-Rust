use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AppBase {
    root: PathBuf,
}

pub(super) fn list(base: AppBase) -> Result<Vec<Context>> {
    if !base.root.is_absolute() {
        return Err(invalid("Expected an absolute appBase"));
    }
    let mut candidates = BTreeMap::<String, PathBuf>::new();
    for entry in std::fs::read_dir(base.root)?.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let name = if kind.is_dir() {
            path.file_name()
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("war"))
        {
            path.file_stem()
        } else {
            continue;
        };
        let Some(name) = name.and_then(|s| s.to_str()) else {
            continue;
        };
        let context = if name == "ROOT" {
            "/".into()
        } else {
            format!("/{name}")
        };
        if descriptor(&context).is_ok() && (kind.is_dir() || !candidates.contains_key(&context)) {
            candidates.insert(context, path);
        }
    }
    Ok(candidates
        .into_iter()
        .map(|(path, doc_base)| Context {
            id: String::new(),
            path,
            doc_base,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn root_and_directory_win_over_war_and_invalid_names() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        std::fs::create_dir(dir.join("ROOT")).unwrap();
        for name in ["ROOT.war", "a.WAR", "bad name.war", "other.zip"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        let rows = list(AppBase { root: dir.into() }).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].path, "/");
        assert_eq!(rows[0].doc_base, dir.join("ROOT"));
        assert_eq!(rows[1].path, "/a");
    }
}
