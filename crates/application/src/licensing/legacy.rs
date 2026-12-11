//! Read only the offline code from a user-selected Electron settings snapshot.
use super::Activation;
use flyenv_shared::{Error, Result};
use rustix::fs::{FileType, Mode, OFlags, Stat, fstat, lstat, open};
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor, value::MapAccessDeserializer},
};
use std::{fmt, fs::File, io::Read, marker::PhantomData, path::Path};

// Same bound as the existing native configuration file picker.
const MAX_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Deserialize)]
struct LegacySettings {
    setup: Option<Object<LegacySetup>>,
}

#[derive(Deserialize)]
struct LegacySetup {
    license: Option<String>,
}

// Derived structs also accept positional arrays. This format requires named JSON fields.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct NamedFields<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for NamedFields<T> {
            type Value = Object<T>;
            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                map: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        deserializer.deserialize_map(NamedFields(PhantomData))
    }
}

fn unreadable() -> Error {
    Error::new(
        "licenseImport",
        "Could not read the selected FlyEnv user.json",
    )
}

pub(super) fn selected_code(path: &Path) -> Result<Activation> {
    if !path.is_absolute() || path.file_name().and_then(|name| name.to_str()) != Some("user.json") {
        return Err(unreadable());
    }
    let selected = lstat(path).map_err(|_| unreadable())?;
    if FileType::from_raw_mode(selected.st_mode) != FileType::RegularFile
        || selected.st_size < 0
        || selected.st_size as u64 > MAX_BYTES
    {
        return Err(unreadable());
    }
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = File::from(open(path, flags, Mode::empty()).map_err(|_| unreadable())?);
    read_snapshot(path, selected, file)
}

fn read_snapshot(path: &Path, selected: Stat, file: File) -> Result<Activation> {
    let matches = |current: Stat| {
        (
            selected.st_dev,
            selected.st_ino,
            selected.st_size,
            selected.st_ctime,
            selected.st_ctime_nsec,
        ) == (
            current.st_dev,
            current.st_ino,
            current.st_size,
            current.st_ctime,
            current.st_ctime_nsec,
        )
    };
    if !matches(fstat(&file).map_err(|_| unreadable())?) {
        return Err(unreadable());
    }
    let mut bytes = Vec::new();
    (&file)
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| unreadable())?;
    if bytes.len() as u64 != selected.st_size as u64
        || !matches(fstat(&file).map_err(|_| unreadable())?)
        || !matches(lstat(path).map_err(|_| unreadable())?)
    {
        return Err(unreadable());
    }
    let Object(settings): Object<LegacySettings> =
        serde_json::from_slice(&bytes).map_err(|_| unreadable())?;
    Ok(Activation {
        code: settings
            .setup
            .and_then(|Object(setup)| setup.license)
            .unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn refuses_changed_aliased_oversized_and_nonregular_selections() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("user.json");
        let parked = home.path().join("old.json");
        fs::write(&path, "{}").unwrap();
        let old = lstat(&path).unwrap();
        let opened = File::open(&path).unwrap();
        fs::rename(&path, &parked).unwrap();
        fs::write(&path, "{}").unwrap();
        assert!(read_snapshot(&path, old, opened).is_err());
        assert!(selected_code(&parked).is_err());
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        assert!(selected_code(&path).is_err());
        fs::remove_file(&path).unwrap();
        symlink(&parked, &path).unwrap();
        assert!(selected_code(&path).is_err());
        assert_eq!(fs::read_to_string(&parked).unwrap(), "{}");
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(selected_code(&path).is_err());
    }
}
