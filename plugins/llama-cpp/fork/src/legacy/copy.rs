use crate::{models::open_absolute_file, runtime};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::{self, File, FileTimes, Metadata, OpenOptions, Permissions},
    io::{self, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, symlink},
    path::{Component, Path, PathBuf},
};

const MAX_DEPTH: usize = 12;
const MAX_MODEL_ENTRIES: usize = 30_000;
const MAX_RUNTIME_ENTRIES: usize = 16_384;
const MAX_MODELS: usize = 5000;
const MAX_JSON: u64 = 1024 * 1024;
const MAX_RUNTIME_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const BUFFER_SIZE: usize = 1024 * 1024;
const SIDECAR: &str = ".flyenv.json";
const RUNTIME_MANIFEST: &str = "flyenv-runtime.json";
const RUNTIME_SUFFIX: &str = "-macos-arm64-metal";

fn invalid(path: &Path, message: &str) -> Error {
    Error::new("legacyImport", format!("{}: {message}", path.display()))
}

fn available(path: &Path) -> Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn validate_absolute(path: &Path) -> Result<()> {
    if !path.is_absolute()
        || path.to_str().is_none()
        || path.components().any(|part| part == Component::ParentDir)
    {
        return Err(invalid(path, "Expected an absolute UTF-8 path"));
    }
    Ok(())
}

fn directory(path: &Path) -> Result<Metadata> {
    let metadata = path.symlink_metadata()?;
    if !metadata.is_dir() || path.canonicalize()? != path {
        return Err(invalid(path, "Expected a canonical directory"));
    }
    Ok(metadata)
}

fn validate_stage(source: &Path, staged: &Path) -> Result<()> {
    validate_absolute(source)?;
    validate_absolute(staged)?;
    directory(source)?;
    directory(staged)?;
    if staged.starts_with(source) || source.starts_with(staged) {
        return Err(invalid(staged, "Source and staging directories overlap"));
    }
    Ok(())
}

fn stamp(m: &Metadata) -> (u64, u64, u32, u64, i64, i64, i64, i64) {
    (
        m.dev(),
        m.ino(),
        m.mode(),
        m.len(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
    )
}

fn verify_identity(path: &Path, before: &Metadata, after: &Metadata) -> Result<()> {
    if stamp(before) != stamp(after) {
        return Err(invalid(path, "Source changed during import"));
    }
    Ok(())
}

fn open_source(path: &Path, info: &Metadata) -> Result<File> {
    if !info.is_file() || info.nlink() != 1 {
        return Err(invalid(path, "Expected a regular file with one link"));
    }
    let file = open_absolute_file(path)?;
    verify_identity(path, info, &file.metadata()?)?;
    Ok(file)
}

fn finish_read(path: &Path, info: &Metadata, file: &File) -> Result<()> {
    verify_identity(path, info, &file.metadata()?)?;
    verify_identity(path, info, &path.symlink_metadata()?)
}

fn create_file(path: &Path) -> Result<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?)
}

fn stream(input: &mut File, length: u64, mut output: impl Write, buffer: &mut [u8]) -> Result<u64> {
    let mut input = input.take(length.saturating_add(1));
    let mut size = 0;
    loop {
        check_active()?;
        let read = input.read(buffer)?;
        if read == 0 {
            return Ok(size);
        }
        output.write_all(&buffer[..read])?;
        size += read as u64;
    }
}

fn copy_file(
    source: &Path,
    info: &Metadata,
    destination: &Path,
    buffer: &mut [u8],
) -> Result<File> {
    let mut input = open_source(source, info)?;
    let mut output = create_file(destination)?;
    let size = stream(&mut input, info.len(), &mut output, buffer)?;
    if size != info.len() {
        return Err(invalid(source, "Source size changed during import"));
    }
    finish_read(source, info, &input)?;
    output.set_times(FileTimes::new().set_modified(info.modified()?))?;
    output.sync_all()?;
    Ok(output)
}

fn read_json(path: &Path, info: &Metadata, buffer: &mut [u8]) -> Result<Vec<u8>> {
    if info.len() > MAX_JSON {
        return Err(invalid(path, "JSON file is too large"));
    }
    let mut file = open_source(path, info)?;
    let mut bytes = Vec::new();
    if stream(&mut file, info.len(), &mut bytes, buffer)? != info.len() {
        return Err(invalid(path, "Source size changed during import"));
    }
    finish_read(path, info, &file)?;
    Ok(bytes)
}

fn sidecar_path(model: &Path) -> PathBuf {
    let mut path = model.as_os_str().to_owned();
    path.push(SIDECAR);
    path.into()
}

fn stage_sidecar(
    source: &Path,
    staged: &Path,
    original: &Path,
    destination: &Path,
    final_root: &Path,
    buffer: &mut [u8],
) -> Result<()> {
    let source = sidecar_path(source);
    let Some(info) = available(&source)? else {
        return Ok(());
    };
    let bytes = read_json(&source, &info, buffer)?;
    let mut value: Value = serde_json::from_slice(&bytes)
        .map_err(|error| invalid(&source, &format!("Invalid model metadata: {error}")))?;
    let fields = value
        .as_object_mut()
        .ok_or_else(|| invalid(&source, "Model metadata must be a JSON object"))?;
    let saved_path = fields
        .get("localPath")
        .and_then(Value::as_str)
        .map(Path::new);
    if saved_path != Some(original) {
        return Err(invalid(
            &source,
            "Model metadata path does not match its original location",
        ));
    }
    fields.insert("localPath".into(), serde_json::json!(destination));
    if fields.contains_key("managedRoot") {
        fields.insert("managedRoot".into(), serde_json::json!(final_root));
    }
    let bytes =
        serde_json::to_vec_pretty(&value).map_err(|error| invalid(&source, &error.to_string()))?;
    let mut output = create_file(&sidecar_path(staged))?;
    output.write_all(&bytes)?;
    output.sync_all()?;
    Ok(())
}

fn safe_name(name: &str) -> bool {
    !name.contains('\\') && !name.chars().any(char::is_control)
}

fn is_gguf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
}

fn check_depth(path: &Path, depth: usize) -> Result<()> {
    check_active()?;
    if depth > MAX_DEPTH {
        return Err(invalid(path, "Maximum import directory depth exceeded"));
    }
    Ok(())
}

fn check_entry(path: &Path, entries: &mut usize, maximum: usize) -> Result<()> {
    check_active()?;
    *entries += 1;
    if *entries > maximum {
        return Err(invalid(path, "Maximum import entry count exceeded"));
    }
    Ok(())
}

struct Models<'a> {
    source: &'a Path,
    staged: &'a Path,
    original: &'a Path,
    final_root: &'a Path,
    paths: BTreeMap<PathBuf, PathBuf>,
    entries: usize,
    buffer: Vec<u8>,
}

impl Models<'_> {
    fn visit(&mut self, relative: &Path, depth: usize) -> Result<()> {
        let source = self.source.join(relative);
        check_depth(&source, depth)?;
        let before = directory(&source)?;
        for entry in fs::read_dir(&source)? {
            check_entry(&source, &mut self.entries, MAX_MODEL_ENTRIES)?;
            let path = entry?.path();
            let info = path.symlink_metadata()?;
            if info.is_symlink() {
                return Err(invalid(
                    &path,
                    "Model directories cannot contain symbolic links",
                ));
            }
            if !info.is_dir() && !is_gguf(&path) {
                continue;
            }
            let name = path
                .file_name()
                .filter(|name| name.to_str().is_some_and(safe_name))
                .ok_or_else(|| invalid(&path, "Invalid model path component"))?;
            let child = relative.join(name);
            if info.is_dir() {
                self.visit(&child, depth + 1)?;
                continue;
            }
            if self.paths.len() == MAX_MODELS {
                return Err(invalid(&path, "Maximum number of imported models exceeded"));
            }
            let staged = self.staged.join(&child);
            fs::create_dir_all(self.staged.join(relative))?;
            copy_file(&path, &info, &staged, &mut self.buffer)?;
            let original = self.original.join(&child);
            let destination = self.final_root.join(&child);
            stage_sidecar(
                &path,
                &staged,
                &original,
                &destination,
                self.final_root,
                &mut self.buffer,
            )?;
            self.paths.insert(original, destination);
        }
        verify_identity(&source, &before, &directory(&source)?)
    }
}

pub(super) fn stage_models(
    source: &Path,
    staged: &Path,
    original: &Path,
    final_root: &Path,
) -> Result<BTreeMap<PathBuf, PathBuf>> {
    validate_stage(source, staged)?;
    validate_absolute(original)?;
    validate_absolute(final_root)?;
    let mut models = Models {
        source,
        staged,
        original,
        final_root,
        paths: BTreeMap::new(),
        entries: 0,
        buffer: vec![0; BUFFER_SIZE],
    };
    models.visit(Path::new(""), 0)?;
    Ok(models.paths)
}

fn dylib(name: &str) -> bool {
    name.starts_with("lib")
        && name.ends_with(".dylib")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
}

fn library_alias(source: &Path, info: &Metadata, name: &str) -> Result<PathBuf> {
    let target = fs::read_link(source)?;
    if !dylib(name) || !target.to_str().is_some_and(dylib) {
        return Err(invalid(
            source,
            "Expected a symbolic link to a sibling dylib",
        ));
    }
    verify_identity(source, info, &source.symlink_metadata()?)?;
    Ok(target)
}

struct RuntimeTree<'a> {
    source: &'a Path,
    staged: &'a Path,
    entries: usize,
    bytes: u64,
    aliases: BTreeMap<PathBuf, PathBuf>,
    buffer: &'a mut [u8],
}

impl RuntimeTree<'_> {
    fn visit(&mut self, relative: &Path, depth: usize) -> Result<()> {
        let source = self.source.join(relative);
        check_depth(&source, depth)?;
        let before = directory(&source)?;
        for entry in fs::read_dir(&source)? {
            check_entry(&source, &mut self.entries, MAX_RUNTIME_ENTRIES)?;
            let path = entry?.path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| safe_name(name))
                .ok_or_else(|| invalid(&path, "Invalid runtime path component"))?;
            let child = relative.join(name);
            let info = path.symlink_metadata()?;
            let destination = self.staged.join(&child);
            if info.is_dir() {
                fs::create_dir(&destination)?;
                self.visit(&child, depth + 1)?;
            } else if info.is_symlink() {
                let sibling = library_alias(&path, &info, name)?;
                self.aliases.insert(child, relative.join(sibling));
            } else {
                self.bytes = self.bytes.saturating_add(info.len());
                if self.bytes > MAX_RUNTIME_BYTES {
                    return Err(invalid(&path, "Runtime exceeds the maximum unpacked size"));
                }
                let output = copy_file(&path, &info, &destination, self.buffer)?;
                if info.mode() & 0o111 != 0 {
                    output.set_permissions(Permissions::from_mode(0o700))?;
                    output.sync_all()?;
                }
            }
        }
        verify_identity(&source, &before, &directory(&source)?)
    }

    fn restore_aliases(&self) -> Result<()> {
        for (alias, link) in &self.aliases {
            check_active()?;
            let path = self.staged.join(alias);
            let mut target = link;
            for _ in 0..16 {
                let Some(next) = self.aliases.get(target) else {
                    break;
                };
                target = next;
            }
            if self.aliases.contains_key(target)
                || !self.staged.join(target).symlink_metadata()?.is_file()
            {
                return Err(invalid(
                    &path,
                    "Dylib alias must resolve to a regular sibling",
                ));
            }
            let name = target
                .file_name()
                .ok_or_else(|| invalid(&path, "Invalid dylib name"))?;
            symlink(name, path)?;
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeManifest {
    release: String,
    platform: String,
    arch: String,
    backend: String,
    executable: Option<PathBuf>,
    cuda_version: Option<Value>,
    companion: Option<Value>,
}

fn validate_runtime(path: &Path, release: &str, buffer: &mut [u8]) -> Result<()> {
    let manifest = path.join(RUNTIME_MANIFEST);
    let bytes = read_json(&manifest, &manifest.symlink_metadata()?, buffer)?;
    let doc: RuntimeManifest = serde_json::from_slice(&bytes)
        .map_err(|error| invalid(&manifest, &format!("Invalid runtime manifest: {error}")))?;
    if doc.release != release
        || doc.platform != "macos"
        || doc.arch != "arm64"
        || doc.backend != "metal"
        || doc.cuda_version.is_some()
        || doc.companion.is_some()
    {
        return Err(invalid(
            &manifest,
            "Runtime metadata does not match the imported release",
        ));
    }
    let executable = doc
        .executable
        .unwrap_or_else(|| PathBuf::from("llama-server"));
    if !executable
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("llama-server"))
        || !executable
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(invalid(&manifest, "Invalid runtime executable path"));
    }
    let executable = path.join(executable);
    let file = open_absolute_file(&executable)?;
    file.set_permissions(Permissions::from_mode(0o700))?;
    file.sync_all()?;
    Ok(())
}

pub(super) fn stage_runtimes(source: &Path, staged: &Path) -> Result<Vec<String>> {
    validate_stage(source, staged)?;
    let before = directory(source)?;
    let mut buffer = vec![0; BUFFER_SIZE];
    let mut entries = 0;
    let mut releases = Vec::new();
    for entry in fs::read_dir(source)? {
        check_entry(source, &mut entries, MAX_RUNTIME_ENTRIES)?;
        let entry = entry?;
        let name = entry.file_name();
        let Some(release) = name
            .to_str()
            .and_then(|name| name.strip_suffix(RUNTIME_SUFFIX))
        else {
            continue;
        };
        if runtime::target(staged, release).is_err() || !entry.file_type()?.is_dir() {
            continue;
        }
        let source = entry.path();
        if available(&source.join(RUNTIME_MANIFEST))?.is_none() {
            continue;
        }
        let destination = staged.join(name.as_os_str());
        fs::create_dir(&destination)?;
        let mut tree = RuntimeTree {
            source: &source,
            staged: &destination,
            entries,
            bytes: 0,
            aliases: BTreeMap::new(),
            buffer: &mut buffer,
        };
        tree.visit(Path::new(""), 0)?;
        tree.restore_aliases()?;
        validate_runtime(&destination, release, tree.buffer)?;
        entries = tree.entries;
        releases.push(release.to_owned());
    }
    verify_identity(source, &before, &directory(source)?)?;
    releases.sort_unstable();
    Ok(releases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_sidecar_moves_with_its_payload_and_mismatches_fail() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let source = root.join("source");
        let staged = root.join("staged");
        fs::create_dir_all(source.join("nested.gguf"))?;
        fs::create_dir(&staged)?;
        let relative = Path::new("nested.gguf/model.GGUF");
        let original = Path::new("/original/models");
        let final_root = root.join("models");
        let payload = source.join(relative);
        fs::write(&payload, b"GGUF")?;
        let sidecar = sidecar_path(&payload);
        let metadata =
            serde_json::json!({"localPath": original.join(relative), "managedRoot": original});
        let source_metadata = metadata.to_string();
        fs::write(&sidecar, &source_metadata)?;
        fs::write(source.join("model.gguf.part"), b"partial")?;
        fs::write(source.join("orphan.gguf.flyenv.json"), b"orphan")?;

        assert_eq!(
            stage_models(&source, &staged, original, &final_root)?,
            BTreeMap::from([(original.join(relative), final_root.join(relative))])
        );
        assert_eq!(fs::read(staged.join(relative))?, b"GGUF");
        assert!(!staged.join("model.gguf.part").exists());
        assert!(!staged.join("orphan.gguf.flyenv.json").exists());
        let result = fs::read(sidecar_path(&staged.join(relative)))?;
        let result: Value = serde_json::from_slice(&result).expect("rewritten sidecar JSON");
        assert_eq!(
            result["localPath"],
            serde_json::json!(final_root.join(relative))
        );
        assert_eq!(result["managedRoot"], serde_json::json!(final_root));
        assert_eq!(
            staged.join(relative).metadata()?.modified()?,
            payload.metadata()?.modified()?
        );
        assert_eq!(fs::read_to_string(&sidecar)?, source_metadata);

        let second = root.join("second-stage");
        fs::create_dir(&second)?;
        assert!(stage_models(&source, &second, Path::new("/other"), &final_root).is_err());
        Ok(())
    }

    #[test]
    fn nested_runtime_preserves_local_library_aliases_and_rejects_escapes() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let source = root.join("source");
        let staged = root.join("staged");
        let release = "b1-macos-arm64-metal";
        let bin = source.join(release).join("bin");
        fs::create_dir_all(&bin)?;
        fs::create_dir(&staged)?;
        fs::write(
            source.join(release).join(RUNTIME_MANIFEST),
            r#"{"release":"b1","platform":"macos","arch":"arm64","backend":"metal","executable":"bin/llama-server"}"#,
        )?;
        fs::write(bin.join("llama-server"), b"fixture")?;
        fs::write(bin.join("libggml.1.dylib"), b"library")?;
        symlink("libggml.1.dylib", bin.join("libggml.dylib"))?;

        assert_eq!(stage_runtimes(&source, &staged)?, vec!["b1"]);
        let staged_bin = staged.join(release).join("bin");
        assert_eq!(fs::read(staged_bin.join("libggml.dylib"))?, b"library");
        assert_eq!(
            fs::read_link(staged_bin.join("libggml.dylib"))?,
            Path::new("libggml.1.dylib")
        );
        assert_ne!(
            staged_bin.join("llama-server").metadata()?.mode() & 0o111,
            0
        );
        assert_eq!(bin.join("llama-server").metadata()?.mode() & 0o111, 0);

        symlink("../liboutside.dylib", bin.join("liboutside.dylib"))?;
        let second = root.join("second-stage");
        fs::create_dir(&second)?;
        assert!(stage_runtimes(&source, &second).is_err());
        Ok(())
    }
}
