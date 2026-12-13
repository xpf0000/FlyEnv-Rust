use super::*;

#[derive(Serialize, Deserialize)]
struct Receipt {
    url: String,
    sha256: [String; 2],
    directory: (u64, u64),
    programs: [Fingerprint; 2],
}

fn programs(dir: &Path) -> Result<[Fingerprint; 2]> {
    let identity = |name: &str| -> Result<Fingerprint> {
        let path = checked_private_file(&dir.join(name), dir)?;
        if path.metadata()?.mode() & 0o111 == 0 {
            return Err(changed());
        }
        Ok(Fingerprint::read(&path)?)
    };
    Ok([identity(FPM)?, identity(CLI)?])
}

pub(super) fn record(dir: &Path, version: &str, sha256: [String; 2]) -> Result<()> {
    let receipt = Receipt {
        url: url(version),
        sha256,
        directory: directory_id(dir)?,
        programs: programs(dir)?,
    };
    serde_json::to_writer(fs::File::create_new(dir.join(RECEIPT))?, &receipt)
        .map_err(|e| Error::new("ownership", e))
}

pub(super) fn snapshot(packages: &Path, dir: &Path, version: &str) -> Result<String> {
    let id = directory_id(packages)?;
    let directory = directory_id(dir)?;
    let receipt = checked_private_file(&dir.join(RECEIPT), dir)?;
    let before = Fingerprint::read(&receipt)?;
    let data: Receipt = serde_json::from_str(&import_config(&receipt)?).map_err(|_| changed())?;
    if data.url != url(version)
        || data.directory != directory
        || !data
            .sha256
            .iter()
            .all(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        || data.programs != programs(dir)?
        || Fingerprint::read(&receipt)? != before
    {
        return Err(changed());
    }
    let bytes = serde_json::to_vec(&(id, before, data)).map_err(|_| changed())?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

impl PhpModule {
    pub(super) fn remove_static(&self, version: &str, identity: &str) -> Result<Option<String>> {
        let root = self.owner.path.join("packages");
        let dir = root.join(format!("static-php-{version}"));
        let bin = dir.join(FPM);
        let check = |path: &Path| -> Result<()> {
            if snapshot(&root, path, version)? != identity {
                return Err(changed());
            }
            Ok(())
        };
        let verify = || {
            check_active()?;
            check(&dir)
        };
        verify()?;
        self.projects.with_runtime_idle(&dir.join(CLI), || {
            self.with_stopped_installation(&bin, verify, || {
                let trash = tempfile::Builder::new()
                    .prefix(".uninstall-")
                    .tempdir_in(&root)?;
                let moved = trash.path().join("package");
                verify()?;
                fs::rename(&dir, &moved)?;
                let recovery = trash.keep();
                self.packages.revision.fetch_add(1, Ordering::Release);
                // A raced replacement must survive both the operation and TempDir drop.
                if check(&moved).is_err() {
                    return Ok(Some(format!(
                        "Installation changed. Files preserved at {}",
                        moved.display()
                    )));
                }
                Ok(fs::remove_dir_all(&recovery)
                    .err()
                    .map(|e| format!("{}: {e}", recovery.display())))
            })
        })
    }
}
