use super::*;
use std::fs;

fn marker(text: &str, rewrite: bool) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    if rewrite {
        return text
            .lines()
            .find(|s| !s.trim().is_empty())
            .and_then(|s| s.strip_prefix("# FlyEnv Tomcat Rewrite site="))
            .is_some_and(digits);
    }
    text.lines()
        .next()
        .and_then(|s| s.strip_prefix("<!-- FlyEnv Tomcat Context site="))
        .and_then(|s| s.strip_suffix(" -->"))
        .and_then(|s| s.split_once(" context="))
        .is_some_and(|(id, context)| {
            digits(id) && !context.is_empty() && context.bytes().all(|c| c.is_ascii_alphanumeric())
        })
}

fn desired(hosts: &BTreeMap<String, &Site>) -> Result<BTreeMap<PathBuf, String>> {
    let mut files = BTreeMap::new();
    for (name, site) in hosts {
        for context in &site.tomcat.contexts {
            if context.native(&site.root, false)? {
                continue;
            }
            files.insert(Path::new(name).join(descriptor(&context.path)?),format!(
                "<!-- FlyEnv Tomcat Context site={} context={} -->\n<Context docBase=\"{}\" />\n",
                site.id,context.id,escape(&context.doc_base.to_string_lossy())));
        }
        if site.tomcat.rewrite.enabled {
            let content = site.tomcat.rewrite.content.replace("\r\n", "\n");
            files.insert(
                Path::new(name).join("rewrite.config"),
                format!(
                    "# FlyEnv Tomcat Rewrite site={}\n{}\n",
                    site.id,
                    content.trim_end_matches('\n')
                ),
            );
        }
    }
    Ok(files)
}

// Copy manual descriptors into the immutable plan. A stale FlyEnv marker
// never authorizes replacing a different, unmarked descriptor.
pub(super) fn prepare(
    base: &Path,
    run: &Path,
    hosts: &BTreeMap<String, &Site>,
) -> Result<Publication> {
    let root = base.join("conf/Catalina");
    let mut files = desired(hosts)?;
    let mut managed = files.clone();
    let mut changes = Publication::default();
    changes.bind(base)?;
    if root.is_symlink() {
        return Err(invalid("Tomcat descriptor directory changed"));
    }
    if root.try_exists()? {
        for dir in fs::read_dir(&root)? {
            let dir = dir?;
            if dir.file_type()?.is_symlink() {
                return Err(invalid("Tomcat Host directory changed"));
            }
            if !dir.file_type()?.is_dir() {
                continue;
            }
            for entry in fs::read_dir(dir.path())? {
                let entry = entry?;
                let rewrite = entry.file_name() == "rewrite.config";
                let path = entry.path();
                if !rewrite && !path.extension().is_some_and(|ext| ext == "xml") {
                    continue;
                }
                let content = documents::read_source(&path, base)?;
                let key = PathBuf::from(dir.file_name()).join(entry.file_name());
                if marker(&content, rewrite) {
                    changes.change(path, Some(content), managed.remove(&key))?;
                    continue;
                }
                if files.insert(key, content).is_some() {
                    return Err(invalid(
                        "Conflicting user-managed Context or rewrite.config",
                    ));
                }
            }
        }
    }
    let dest = run.join("conf/Catalina");
    for (relative, content) in files {
        let path = dest.join(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| invalid("Invalid descriptor path"))?,
        )?;
        documents::write(&path, &content)?;
    }
    for (key, text) in managed {
        changes.change(root.join(key), None, Some(text))?;
    }
    Ok(changes)
}
