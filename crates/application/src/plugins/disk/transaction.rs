//! Stage archives outside the discovery tree but on the same volume. Move
//! package directories with no-replace semantics, including during recovery.
use super::*;
use rustix::fs::{RenameFlags, mkdirat, renameat, renameat_with, unlinkat};
use std::io::Write;

impl Anchor {
    // Absence is an empty catalog for inspection only, never a successful write.
    pub(in crate::plugins) fn transaction<T>(
        &self,
        run: impl FnOnce(&Scope) -> Result<T>,
    ) -> Result<T> {
        self.inspect(|scope| run(scope).map(Some))?
            .ok_or_else(|| Error::new("missing", "Plugin data root is unavailable"))
    }

    pub(in crate::plugins) fn stage(&self) -> Result<tempfile::TempDir> {
        self.transaction(|scope| {
            let tmp = tempfile::Builder::new()
                .prefix(".plugin-stage-")
                .tempdir_in(&self.path)?;
            let relative = Path::new(tmp.path().file_name().ok_or_else(changed)?);
            if object(&scope.parent(relative)?)? != object(&File::open(tmp.path())?)? {
                return Err(changed());
            }
            Ok(tmp)
        })
    }
}
impl Scope {
    // The only visible destination is complete and synced. On failure, remove
    // our own temporary name only if it still points at the open descriptor.
    fn publish_private(
        &self,
        path: &Path,
        replace: bool,
        write: impl FnOnce(&mut File) -> std::io::Result<()>,
    ) -> Result<File> {
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce)
            .map_err(|_| Error::new("random", "Cannot create plugin transaction"))?;
        let tmp = format!(".plugins-{:032x}.tmp", u128::from_ne_bytes(nonce));
        let tmp = Path::new(&tmp);
        let mut file = File::from(
            openat(
                &self.base,
                tmp,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(io)?,
        );
        let result = (|| -> Result<()> {
            write(&mut file)?;
            file.sync_all()?;
            self.verify()?;
            flyenv_platform::command::check_active()?;
            let stamp = Stamp::from(fstat(&file).map_err(io)?);
            if stamp.links != 1 || self.lookup(tmp)?.map(Stamp::from) != Some(stamp) {
                return Err(changed());
            }
            if replace {
                renameat(&self.base, tmp, &self.base, path).map_err(io)
            } else {
                renameat_with(&self.base, tmp, &self.base, path, RenameFlags::NOREPLACE).map_err(io)
            }
        })();
        if let Err(error) = result {
            if let (Ok(opened), Ok(Some(found))) = (object(&file), self.lookup(tmp)) {
                let seen = Stamp::from(found);
                if opened == (seen.dev, seen.ino)
                    && let Err(cleanup) = unlinkat(&self.base, tmp, AtFlags::empty())
                {
                    tracing::warn!(
                        code = cleanup.raw_os_error(),
                        "Plugin temporary file cleanup failed"
                    );
                }
            }
            return Err(error);
        }
        Ok(file)
    }

    fn track_published(&self, path: &Path, file: &File) -> Result<()> {
        self.seen.borrow_mut().retain(|(p, _)| p != path);
        let stamp = Stamp::from(fstat(file).map_err(io)?);
        if stamp.links != 1 || self.observe(path)?.map(Stamp::from) != Some(stamp) {
            return Err(changed());
        }
        Ok(())
    }

    pub(in crate::plugins) fn publish_state(&self, bytes: &[u8]) -> Result<()> {
        if bytes.len() > 4 * 1024 * 1024 {
            return Err(Error::new("size", "Plugin state exceeds the file limit"));
        }
        let path = Path::new("plugins.json");
        let replace = self.exists(path)?;
        if replace {
            self.regular(path)?;
        }
        let file = self.publish_private(path, replace, |fd| fd.write_all(bytes))?;
        self.committed.set(true);
        if let Err(error) = self.track_published(path, &file) {
            tracing::warn!(
                code = error.code,
                "Plugin state committed but file identity changed"
            );
        }
        Ok(())
    }

    pub(in crate::plugins) fn install_secret(&self, existing: bool) -> Result<String> {
        let path = Path::new(".plugin-install-secret");
        if self.exists(path)? {
            let raw = self.text(path, 16384)?;
            let text = raw.trim();
            if !text.is_empty() && !text.starts_with("enc:") {
                return Ok(text.to_owned());
            }
            return Err(Error::new(
                "plugin_identity",
                "Installation identity unavailable",
            ));
        }
        if existing {
            return Err(Error::new(
                "plugin_identity",
                "Missing installation identity",
            ));
        }
        let mut random = [0; 32];
        getrandom::fill(&mut random).map_err(|_| changed())?;
        let secret = random
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>();
        let file = self.publish_private(path, false, |fd| fd.write_all(secret.as_bytes()))?;
        self.track_published(path, &file)?;
        Ok(secret)
    }

    pub(in crate::plugins) fn ensure_plugins(&self) -> Result<()> {
        self.verify()?;
        match mkdirat(&self.base, "plugins", Mode::RWXU) {
            Ok(()) => self.forget_package_observations(),
            Err(e) if e == rustix::io::Errno::EXIST => (),
            Err(e) => return Err(io(e)),
        }
        if self.plugins.borrow().is_none() {
            *self.plugins.borrow_mut() = Some(self.parent(Path::new("plugins"))?);
        }
        self.verify_root()
    }
    pub(in crate::plugins) fn remove_empty_root(&self, root: &Path) {
        if let Some(name) = root.file_name()
            && let Ok(parent) = self.parent(Path::new("plugins"))
        {
            let _ = rustix::fs::unlinkat(&parent, name, AtFlags::REMOVEDIR);
        }
    }
    fn forget_package_observations(&self) {
        self.seen.borrow_mut().retain(|(p, _)| {
            p == Path::new("plugins.json") || p == Path::new(".plugin-install-secret")
        });
    }

    pub(in crate::plugins) fn move_package(
        &self,
        from: &Path,
        to: &Path,
        rollback: bool,
    ) -> Result<()> {
        let src = self.parent(from.parent().ok_or_else(changed)?)?;
        let dest = self.parent(to.parent().ok_or_else(changed)?)?;
        let name = from.file_name().ok_or_else(changed)?;
        let expected = File::from(openat(&src, name, DIR, Mode::empty()).map_err(io)?);
        if !rollback {
            self.verify()?;
            flyenv_platform::command::check_active()?;
        } else {
            // A registry conflict must not block recovery. The owner of the
            // source, however, must be exactly the one that we moved there.
            self.verify_root()?;
            let moved = self.moved.borrow();
            let (_, original) = moved
                .iter()
                .find(|(path, _)| path == from)
                .ok_or_else(changed)?;
            if object(original)? != object(&expected)? {
                return Err(changed());
            }
        }
        renameat_with(
            &src,
            name,
            &dest,
            to.file_name().ok_or_else(changed)?,
            RenameFlags::NOREPLACE,
        )
        .map_err(io)?;
        // The move succeeded. Do not report a failure here: the caller must
        // first record its rollback step. Verify these handles before commit.
        self.forget_package_observations();
        let mut moved = self.moved.borrow_mut();
        for (path, _) in moved.iter_mut() {
            if let Ok(tail) = path.strip_prefix(from) {
                *path = to.join(tail);
            }
        }
        moved.push((to.to_owned(), expected));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::MetadataExt};

    #[test]
    fn missing_catalog_root_is_empty_only_for_readers() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("absent");
        let anchor = Anchor::new(&root);
        assert!(!anchor.inspect(|_| Ok(true))?);
        assert_eq!(
            anchor
                .transaction(|dir| dir.publish_state(b"{}"))
                .unwrap_err()
                .code,
            "missing"
        );
        assert!(anchor.stage().is_err());
        assert!(!root.exists());
        Ok(())
    }

    #[test]
    fn failed_secret_write_or_competing_publisher_leaves_no_partial_identity() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let anchor = Anchor::new(root);
        let name = Path::new(".plugin-install-secret");
        let path = root.join(name);
        anchor.transaction(|dir| {
            let error = dir.publish_private(name, false, |fd| {
                fd.write_all(b"partial")?;
                assert!(!path.exists());
                Err(std::io::Error::other("short write"))
            });
            assert!(error.is_err());
            assert_eq!(fs::read_dir(root)?.count(), 0);
            let error = dir.publish_private(name, false, |fd| {
                fd.write_all(b"losing writer")?;
                fs::write(&path, b"winner")
            });
            assert!(error.is_err());
            assert_eq!(fs::read(&path)?, b"winner");
            assert_eq!(fs::read_dir(root)?.count(), 1);
            Ok(())
        })?;
        fs::remove_file(&path)?;
        assert!(anchor.transaction(|dir| dir.install_secret(true)).is_err());
        assert!(!path.exists());
        let secret = anchor.transaction(|dir| dir.install_secret(false))?;
        assert_eq!(secret.len(), 64);
        assert_eq!(fs::metadata(&path)?.mode() & 0o777, 0o600);
        assert!(anchor.transaction(|dir| dir.install_secret(true))? == secret);
        Ok(())
    }

    #[test]
    fn successful_registry_rename_is_final_even_if_verification_later_fails() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let anchor = Anchor::new(root);
        fs::write(root.join("plugins.json"), "old")?;
        let ignored = Path::new("other");
        let ok = anchor.transaction(|dir| {
            assert!(!dir.exists(ignored)?);
            dir.publish_state(b"committed")?;
            fs::write(root.join(ignored), "changed")?;
            assert!(dir.verify().is_err());
            Ok(true)
        })?;
        assert!(ok);
        assert_eq!(fs::read(root.join("plugins.json"))?, b"committed");
        Ok(())
    }

    #[test]
    fn moved_package_identity_is_checked_before_commit_and_before_rollback() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let anchor = Anchor::new(root);
        let from = Path::new("plugins/demo");
        let backup = Path::new("backup");
        fs::create_dir_all(root.join(from))?;
        fs::write(root.join(from).join("original"), "old")?;
        fs::write(root.join("plugins.json"), "old state")?;
        let result = anchor.transaction(|dir| {
            dir.move_package(from, backup, false)?;
            fs::rename(root.join(backup), root.join("preserved"))?;
            fs::create_dir(root.join(backup))?;
            assert!(dir.publish_state(b"new state").is_err());
            dir.move_package(backup, from, true)
        });
        assert!(result.is_err());
        assert_eq!(fs::read(root.join("plugins.json"))?, b"old state");
        assert_eq!(fs::read(root.join("preserved/original"))?, b"old");
        assert!(root.join(backup).exists() && !root.join(from).exists());
        Ok(())
    }

    #[test]
    fn registry_conflict_allows_restoring_original_without_overwriting_siblings() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let anchor = Anchor::new(root);
        let from = Path::new("plugins/demo");
        let backup = Path::new("backup");
        let state = Path::new("plugins.json");
        fs::create_dir_all(root.join(from))?;
        fs::write(root.join(from).join("original"), "old")?;
        let result = anchor.transaction(|dir| {
            assert!(!dir.exists(state)?);
            dir.move_package(from, backup, false)?;
            fs::write(root.join(state), "other writer")?;
            let error = dir.publish_state(b"replacement").unwrap_err();
            fs::create_dir(root.join(from))?;
            assert!(dir.move_package(backup, from, true).is_err());
            fs::remove_dir(root.join(from))?;
            dir.move_package(backup, from, true)?;
            Err::<(), _>(error)
        });
        assert!(result.is_err());
        assert_eq!(fs::read(root.join(state))?, b"other writer");
        assert_eq!(fs::read(root.join(from).join("original"))?, b"old");
        assert!(!root.join(backup).exists());
        Ok(())
    }

    #[test]
    fn first_install_rebases_nested_moves_before_rechecking_package_ownership() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let anchor = Anchor::new(root);
        let stage = anchor.stage()?;
        let base = Path::new(stage.path().file_name().unwrap());
        let from = base.join("unpacked");
        let publish = base.join("publish");
        let destination = Path::new("plugins/demo");
        fs::create_dir(root.join(&from))?;
        fs::create_dir(root.join(&publish))?;
        fs::write(root.join(&from).join("plugin.json"), "fixture")?;
        anchor.transaction(|dir| {
            assert!(!dir.exists(Path::new("plugins"))?);
            dir.install_secret(false)?;
            dir.ensure_plugins()?;
            dir.move_package(&from, &publish.join("1.0.0"), false)?;
            dir.move_package(&publish, destination, false)?;
            assert_eq!(dir.folders(destination)?, [destination.join("1.0.0")]);
            dir.publish_state(b"installed")?;
            dir.verify()
        })?;
        assert_eq!(fs::read(root.join("plugins.json"))?, b"installed");
        assert_eq!(
            fs::read(root.join("plugins/demo/1.0.0/plugin.json"))?,
            b"fixture"
        );
        Ok(())
    }
}
