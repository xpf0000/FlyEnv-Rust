use serde::Serialize;
use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

pub fn read<T: serde::de::DeserializeOwned + Default>(
    root: &Path,
    file: &str,
) -> Result<T, String> {
    match fs::read(root.join(file)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn write<T: Serialize>(root: &Path, file: &str, settings: T) -> Result<T, String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut tmp, &settings).map_err(|e| e.to_string())?;
    tmp.flush()
        .and_then(|()| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    tmp.persist(root.join(file)).map_err(|e| e.to_string())?;
    Ok(settings)
}
