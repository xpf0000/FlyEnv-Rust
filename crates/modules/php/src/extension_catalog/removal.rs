//! Confirm the same library in the selected PHP installation. Removing an
//! extension does not remove a package or alter any ini file.
use super::{approval::changed, *};
use flyenv_module_api::package_catalog::related::Removal;
use rustix::fs::{AtFlags, FileType, Mode, OFlags, open, statat, unlinkat};
use std::{fs, io, os::unix::fs::MetadataExt};

fn allowed(
    folder: &Path,
    bin: &Path,
    source: PackageSource,
    series: &str,
    manager: &Path,
) -> Result<bool> {
    let prefix = bin.parent().and_then(Path::parent).ok_or_else(changed)?;
    if prefix.parent().is_none() {
        return Ok(false);
    }
    if folder.starts_with(prefix.join("extensions"))
        || folder.starts_with(prefix.join("lib/extensions"))
    {
        return Ok(true);
    }
    Ok(match source {
        PackageSource::Port => {
            folder.starts_with(prefix.join(format!("lib/php{}", series.replace('.', ""))))
        }
        PackageSource::Brew => {
            folder.starts_with(prefix.join("lib/php"))
                || folder.starts_with(related::homebrew_prefix(manager)?.join("lib/php"))
        }
    })
}

impl PhpModule {
    pub(super) fn remove_extension(&self, request: Removal) -> Result<()> {
        if !request.confirmed || request.revision.is_empty() {
            return Err(changed());
        }
        let catalog = self.extension_catalog(Query {
            bin: request.bin.clone(),
            list: true,
        })?;
        if request.manager_path != Path::new(&catalog.manager_path)
            || !matches!(
                (request.source, catalog.source),
                (PackageSource::Port, Source::Port) | (PackageSource::Brew, Source::Brew)
            )
        {
            return Err(changed());
        }
        let row = catalog
            .rows
            .iter()
            .find(|row| row.lib_name == request.name)
            .ok_or_else(changed)?;
        let paths = self.paths(&request.bin)?;
        let path = self.extension_directory(&request.bin)?;
        if !allowed(
            &path,
            &request.bin,
            request.source,
            &paths.series,
            &request.manager_path,
        )? {
            return Err(Error::new(
                "ownership",
                "Cannot remove a library outside the PHP installation",
            ));
        }
        let directory = fs::File::from(
            open(
                &path,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY,
                Mode::empty(),
            )
            .map_err(io::Error::from)?,
        );
        let name = row.soname.as_str();
        let inspect =
            || statat(&directory, name, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from);
        let selected = inspect()?;
        if FileType::from_raw_mode(selected.st_mode) != FileType::RegularFile
            || selected.st_nlink != 1
        {
            return Err(changed());
        }
        let current = self.extension_files(&request.bin)?;
        if current.revision != request.revision
            || path != current.path
            || !current.files.contains(&row.soname)
        {
            return Err(changed());
        }
        let actual = path.symlink_metadata()?;
        let opened = directory.metadata()?;
        let latest = inspect()?;
        if (actual.dev(), actual.ino()) != (opened.dev(), opened.ino())
            || (selected.st_dev, selected.st_ino) != (latest.st_dev, latest.st_ino)
            || latest.st_nlink != 1
        {
            return Err(changed());
        }
        flyenv_platform::command::check_active()?;
        unlinkat(directory, name, AtFlags::empty()).map_err(io::Error::from)?;
        Ok(())
    }
}
