mod codec;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod destination;
mod effects;
mod system_codec;

use self::codec::{encode, problem, reader, transform};
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result, lock};
use image::{DynamicImage, ImageFormat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

const FORMATS: &[&str] = &["jpeg", "jpg", "png", "webp", "avif", "gif", "tiff", "heif"];
const INPUT_LIMIT: u64 = 128 * 1024 * 1024;
const TRIAL_SECONDS: u64 = 3 * 24 * 3600;

type Entitlement = dyn Fn() -> Result<bool> + Send + Sync;

// Only a native save dialog may claim an export. The module still resolves
// the preview generation and format and owns the ordinary write.
pub type RefusedPreview = Box<dyn FnOnce(&[u8], Error) -> Result<bool> + Send>;
type ClaimPreview = dyn Fn(&Path, &str) -> Result<Option<RefusedPreview>> + Send + Sync;
#[derive(Clone)]
pub struct PreviewDestination {
    pub claim: std::sync::Arc<ClaimPreview>,
    pub retire: std::sync::Arc<dyn Fn(&str) + Send + Sync>,
}

pub(super) struct Images {
    pub(super) destination: Option<PreviewDestination>,
    root: PathBuf,
    settings: Mutex<()>,
    batch: Mutex<()>,
    progress: Mutex<Vec<Item>>,
    previews: Mutex<HashMap<String, SavedPreview>>,
    next_preview: AtomicU64,
    entitlement: Box<Entitlement>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Preferences {
    #[serde(default)]
    config: Value,
    #[serde(default)]
    trial_start: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Settings {
    config: String,
    trial: &'static str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ImageConfig {
    config: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Paths {
    paths: Vec<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PreviewInput {
    path: PathBuf,
    kind: String,
    format: String,
    config: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct BatchInput {
    paths: Vec<PathBuf>,
    directory: PathBuf,
    overwrite: bool,
    config: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Export {
    path: PathBuf,
    preview_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageInfo {
    width: u32,
    height: u32,
    size: usize,
    format: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Item {
    path: PathBuf,
    info: Option<ImageInfo>,
    error: Option<String>,
    output: Option<PathBuf>,
}

struct SavedPreview {
    generation: u64,
    format: String,
    file: tempfile::NamedTempFile,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Preview {
    original: ImageInfo,
    result: ImageInfo,
    before: String,
    after: String,
    preview_id: String,
}

#[derive(Serialize)]
pub(super) struct Batch {
    items: Vec<Item>,
    trial: &'static str,
}

impl Images {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            settings: Mutex::new(()),
            batch: Mutex::new(()),
            progress: Mutex::new(Vec::new()),
            previews: Mutex::new(HashMap::new()),
            next_preview: AtomicU64::new(0),
            entitlement: Box::new(|| Ok(false)),
            destination: None,
        }
    }

    pub(super) fn set_entitlement(
        &mut self,
        entitlement: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) {
        self.entitlement = Box::new(entitlement);
    }

    fn file(&self) -> PathBuf {
        self.root.join("image-compress.json")
    }

    fn preferences(&self) -> Result<Preferences> {
        let path = self.file();
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(Preferences::default());
        }
        let path = flyenv_core::files::checked_private_file(&path, &self.root)?;
        let file = File::open(path)?;
        if file.metadata()?.len() > 65_536 {
            return Err(problem("Image settings exceed the size limit"));
        }
        serde_json::from_reader(file).map_err(problem)
    }

    fn write_preferences(&self, preferences: &Preferences) -> Result<()> {
        let encoded = serde_json::to_vec(preferences).map_err(problem)?;
        if encoded.len() > 65_536 {
            return Err(problem("Image settings exceed the size limit"));
        }
        let path = self.file();
        if path.try_exists()? || path.is_symlink() {
            flyenv_core::files::checked_private_file(&path, &self.root)?;
        }
        publish(&path, &encoded, true)
    }

    fn trial(&self, start: u64, now: u64) -> Result<&'static str> {
        Ok(if (self.entitlement)()? {
            "licensed"
        } else if start == 0 {
            "available"
        } else if now >= start && now - start <= TRIAL_SECONDS {
            "running"
        } else {
            "expired"
        })
    }

    pub(super) fn settings(&self) -> Result<Settings> {
        let _guard = lock(&self.settings)?;
        let stored = self.preferences()?;
        Ok(Settings {
            config: stored.config.to_string(),
            trial: self.trial(stored.trial_start, now()?)?,
        })
    }

    pub(super) fn save_settings(&self, input: ImageConfig) -> Result<bool> {
        let _guard = lock(&self.settings)?;
        let mut stored = self.preferences()?;
        stored.config = parse_config(&input.config)?;
        self.write_preferences(&stored)?;
        Ok(true)
    }

    fn start_trial(&self) -> Result<&'static str> {
        let _guard = lock(&self.settings)?;
        let mut stored = self.preferences()?;
        let now = now()?;
        match self.trial(stored.trial_start, now)? {
            "expired" => Err(Error::new(
                "imageTrialExpired",
                "The image compression trial has expired",
            )),
            "available" => {
                stored.trial_start = now;
                self.write_preferences(&stored)?;
                Ok("started")
            }
            status => Ok(status),
        }
    }

    pub(super) fn preview(&self, input: PreviewInput) -> Result<Preview> {
        let key = if input.kind == "compress" {
            format!("compress:{}", input.format)
        } else {
            input.kind.clone()
        };
        let generation = self.next_preview.fetch_add(1, Ordering::Relaxed) + 1;
        let (mut result, encoded) = render_preview(input)?;
        if encoded.len() as u64 > INPUT_LIMIT {
            return Err(problem("Preview export exceeds 128 MiB"));
        }
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(&encoded)?;
        let mut previews = lock(&self.previews)?;
        if previews
            .get(&key)
            .is_some_and(|saved| saved.generation > generation)
        {
            return Err(problem("Preview was superseded"));
        }
        result.preview_id = generation.to_string();
        let retired = previews.insert(
            key,
            SavedPreview {
                generation,
                format: result.result.format.clone(),
                file,
            },
        );
        drop(previews);
        if let (Some(old), Some(owner)) = (retired, &self.destination) {
            (owner.retire)(&old.generation.to_string());
        }
        Ok(result)
    }

    fn preview_bytes(&self, input: &Export) -> Result<Vec<u8>> {
        let generation = input.preview_id.parse::<u64>().map_err(problem)?;
        let (format, file) = {
            let previews = lock(&self.previews)?;
            let saved = previews
                .values()
                .find(|saved| saved.generation == generation)
                .ok_or_else(|| problem("Refresh the preview before saving"))?;
            (saved.format.clone(), saved.file.reopen()?)
        };
        let extension = suffix(&input.path).ok_or_else(|| problem("Invalid image extension"))?;
        let normalized = |value: String| {
            if value == "jpg" {
                "jpeg".to_owned()
            } else {
                value
            }
        };
        if normalized(format) != normalized(extension) {
            return Err(problem("The save extension must match the image format"));
        }
        let mut bytes = Vec::new();
        file.take(INPUT_LIMIT + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    pub(super) fn export(&self, input: Export) -> Result<bool> {
        let bytes = self.preview_bytes(&input).inspect_err(|_| {
            if let Some(owner) = &self.destination {
                (owner.retire)(&input.preview_id);
            }
        })?;
        let selected = match self.destination.as_ref() {
            Some(owner) => {
                let selected = (owner.claim)(&input.path, &input.preview_id)?;
                // A concurrent render may retire the picker binding between
                // opening the preview and claiming the destination. An old
                // preview must never silently become an unbound export.
                let generation = input.preview_id.parse::<u64>().map_err(problem)?;
                if !lock(&self.previews)?
                    .values()
                    .any(|file| file.generation == generation)
                {
                    return Err(problem("Refresh the preview before saving"));
                }
                selected
            }
            None => None,
        };
        match flyenv_core::files::export_bytes(&input.path, &self.root, &bytes) {
            Ok(()) => Ok(true),
            // The original binary writer enters the scoped second ordinary
            // attempt on any initial failure. Only that retry can elevate.
            Err(error) => match selected {
                Some(retry) => retry(&bytes, error),
                None => Err(error),
            },
        }
    }

    pub(super) fn progress(&self) -> Result<Vec<Item>> {
        Ok(lock(&self.progress)?.clone())
    }

    pub(super) fn batch(&self, input: BatchInput) -> Result<Batch> {
        let _guard = self
            .batch
            .try_lock()
            .map_err(|_| problem("An image batch is already running"))?;
        if input.paths.is_empty() || input.paths.len() > 5_000 {
            return Err(problem("Select between 1 and 5000 images"));
        }
        let directory = input.directory.canonicalize()?;
        if !directory.is_dir() {
            return Err(problem("Select an output directory"));
        }
        let config = parse_config(&input.config)?;
        let format = optional_format(&config)?;
        if directory.starts_with(&self.root) {
            return Err(problem(
                "Choose a destination outside FlyEnv's private data",
            ));
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let destination = destination::Directory::open(&directory)?;
        let trial = self.start_trial()?;
        let mut seen = HashSet::new();
        let paths: Vec<_> = input
            .paths
            .into_iter()
            .filter_map(|path| {
                let resolved = if path.is_symlink() {
                    path
                } else {
                    path.canonicalize().unwrap_or(path)
                };
                seen.insert(resolved.clone()).then_some(resolved)
            })
            .collect();
        let base = common_directory(&paths);
        let mut plan = Vec::new();
        let mut uses = HashMap::new();
        let sources: HashSet<_> = paths.iter().map(|path| fold_path(path)).collect();
        for path in &paths {
            let planned = destinations(path, base.as_deref(), &directory, input.overwrite, format);
            if let Ok((output, backup)) = &planned {
                *uses.entry(fold_path(output)).or_insert(0usize) += 1;
                if let Some(backup) = backup {
                    *uses.entry(fold_path(backup)).or_insert(0) += 1;
                }
            }
            plan.push((path, planned));
        }
        // Allocate copies before starting workers, with every input and planned target reserved.
        if !input.overwrite {
            for (path, planned) in &mut plan {
                let Ok((output, _)) = planned else { continue };
                let key = fold_path(output);
                if key == fold_path(path) && uses.get(&key) == Some(&1) {
                    *planned = copy_path(output, &sources, &uses).map(|copy| {
                        uses.insert(fold_path(&copy), 1);
                        (copy, None)
                    });
                }
            }
        }
        // Bound peak memory: every worker owns decoded pixels and encoder buffers.
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(2)
            .min(plan.len());
        let queue = Mutex::new(plan.into_iter().enumerate());
        let items = std::thread::scope(|scope| {
            let worker = || -> Result<Vec<(usize, Item)>> {
                let mut done = Vec::new();
                loop {
                    let next = lock(&queue)?.next();
                    let Some((index, (path, planned))) = next else {
                        break;
                    };
                    let outcome = (|| {
                        if path.starts_with(&self.root) || path.is_symlink() {
                            return Err(problem(
                                "Select an image outside FlyEnv’s private data and symbolic links",
                            ));
                        }
                        let (output, backup) = planned?;
                        for target in std::iter::once(&output).chain(backup.iter()) {
                            if Path::new(&fold_path(target)).starts_with(fold_path(&self.root)) {
                                return Err(problem(
                                    "Choose a destination outside FlyEnv’s private data",
                                ));
                            }
                            if uses.get(&fold_path(target)) != Some(&1)
                                || (sources.contains(&fold_path(target))
                                    && !(input.overwrite && target == path && *target == output))
                            {
                                return Err(problem("Image destinations overlap"));
                            }
                        }
                        #[cfg(any(target_os = "macos", target_os = "linux"))]
                        let source = destination::Source::new(path)?;
                        #[cfg(any(target_os = "macos", target_os = "linux"))]
                        let (bytes, decoded, original) = decode(source.bytes()?)?;
                        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
                        let (bytes, decoded, original) = load(path)?;
                        let format = format.unwrap_or(&original.format);
                        let image = transform(decoded, &config, matches!(format, "jpeg" | "jpg"))?;
                        let encoded = codec::encode_source(&image, format, &config, &bytes)?;
                        #[cfg(any(target_os = "macos", target_os = "linux"))]
                        if let Some(backup) = backup.as_ref() {
                            destination.save(&directory, backup, &bytes, true)?;
                            source.publish(path, &bytes, &output, &encoded)?;
                        } else {
                            destination.save(&directory, &output, &encoded, false)?;
                        }
                        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
                        {
                            if let Some(backup) = backup.as_ref() {
                                safe_parent(&directory, backup)?;
                                if backup.try_exists()? {
                                    if read_image(backup)? != bytes {
                                        return Err(problem("A different backup already exists"));
                                    }
                                } else {
                                    publish(backup, &bytes, false)?;
                                }
                            }
                            if input.overwrite && read_image(path)? != bytes {
                                return Err(problem("Source image changed during processing"));
                            }
                            if !input.overwrite || &output != path {
                                safe_parent(
                                    if input.overwrite {
                                        path.parent()
                                            .ok_or_else(|| problem("Missing source directory"))?
                                    } else {
                                        &directory
                                    },
                                    &output,
                                )?;
                            }
                            publish(&output, &encoded, input.overwrite && &output == path)?;
                        }
                        Ok((info(&image, encoded.len(), format), output))
                    })();
                    let result = item(path.clone(), outcome);
                    lock(&self.progress)?.push(result.clone());
                    done.push((index, result));
                }
                Ok(done)
            };
            let handles: Vec<_> = (1..workers).map(|_| scope.spawn(worker)).collect();
            let mut done = worker()?;
            for handle in handles {
                done.extend(
                    handle
                        .join()
                        .map_err(|_| problem("Image worker failed"))??,
                );
            }
            Ok::<_, Error>(done)
        });
        lock(&self.progress)?.clear();
        let mut items = items?;
        items.sort_unstable_by_key(|(index, _)| *index);
        let items = items.into_iter().map(|(_, item)| item).collect();
        Ok(Batch { items, trial })
    }
}

fn now() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(problem)?
        .as_secs())
}

fn fold_path(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn common_directory(paths: &[PathBuf]) -> Option<PathBuf> {
    let mut common = paths.first()?.parent()?.to_owned();
    for path in paths {
        while !path.starts_with(&common) || path == &common {
            common = common.parent()?.to_owned();
        }
    }
    Some(common)
}

fn copy_path(
    output: &Path,
    sources: &HashSet<String>,
    uses: &HashMap<String, usize>,
) -> Result<PathBuf> {
    let stem = output
        .file_stem()
        .ok_or_else(|| problem("Missing image name"))?;
    for number in 1..=5000 {
        let mut name = stem.to_owned();
        name.push("-compressed");
        if number > 1 {
            name.push(format!("-{number}"));
        }
        if let Some(ext) = output.extension() {
            name.push(".");
            name.push(ext);
        }
        let candidate = output.with_file_name(name);
        let key = fold_path(&candidate);
        if sources.contains(&key) || uses.contains_key(&key) {
            continue;
        }
        // A dangling symlink also occupies a name. Publication still requires no replacement.
        match fs::symlink_metadata(&candidate) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(candidate),
            Err(e) => return Err(e.into()),
            Ok(_) => {}
        }
    }
    Err(problem("No free image copy name"))
}

fn destinations(
    path: &Path,
    base: Option<&Path>,
    directory: &Path,
    overwrite: bool,
    format: Option<&str>,
) -> Result<(PathBuf, Option<PathBuf>)> {
    let basename = path
        .file_name()
        .ok_or_else(|| problem("Image path is missing a filename"))?;
    let relative = base
        .and_then(|base| path.strip_prefix(base).ok())
        .unwrap_or_else(|| Path::new(basename));
    if !path.is_absolute()
        || !relative
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
    {
        return Err(problem("Invalid image path"));
    }
    let mut output = if overwrite {
        path.to_owned()
    } else {
        directory.join(relative)
    };
    if let Some(format) = format {
        output.set_extension(format);
    }
    let backup = overwrite.then(|| directory.join(relative));
    Ok((output, backup))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn safe_parent(base: &Path, output: &Path) -> Result<()> {
    let parent = output
        .parent()
        .ok_or_else(|| problem("Image path is missing a parent directory"))?;
    let relative = parent.strip_prefix(base).map_err(problem)?;
    let mut current = base.to_owned();
    for name in relative.components() {
        if !matches!(name, std::path::Component::Normal(_)) {
            return Err(problem("Invalid output directory"));
        }
        current.push(name);
        match fs::create_dir(&current) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error.into()),
        }
        if !current.symlink_metadata()?.is_dir() {
            return Err(problem("Invalid output directory"));
        }
    }
    Ok(())
}

fn publish(path: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    if !path.is_absolute() || path.is_symlink() {
        return Err(problem("Invalid output file"));
    }
    let parent = path
        .parent()
        .ok_or_else(|| problem("Missing output directory"))?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    if replace && path.is_file() {
        tmp.as_file()
            .set_permissions(path.metadata()?.permissions())?;
    }
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(path).map_err(|error| error.error)?;
    } else {
        tmp.persist_noclobber(path).map_err(|error| error.error)?;
    }
    Ok(())
}

fn optional_format(config: &Value) -> Result<Option<&str>> {
    match config["format"].as_str() {
        None | Some("none") => Ok(None),
        Some(value) if FORMATS.contains(&value) => Ok(Some(value)),
        Some(value) => Err(problem(format!("Unsupported output format: {value}"))),
    }
}

fn suffix(path: &Path) -> Option<String> {
    let value = path.extension()?.to_str()?.to_ascii_lowercase();
    FORMATS.contains(&value.as_str()).then_some(value)
}

fn read_image(path: &Path) -> Result<Vec<u8>> {
    if !path.is_absolute() || !path.symlink_metadata()?.is_file() {
        return Err(problem("Select a regular image file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(INPUT_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > INPUT_LIMIT {
        return Err(problem("Image exceeds 128 MiB"));
    }
    Ok(bytes)
}

fn heif_format(bytes: &[u8]) -> Option<&'static str> {
    if bytes.get(4..8)? != b"ftyp" {
        return None;
    }
    match bytes.get(8..12)? {
        b"avif" | b"avis" => Some("avif"),
        b"heic" | b"heix" | b"mif1" | b"msf1" => Some("heif"),
        _ => None,
    }
}

fn load(path: &Path) -> Result<(Vec<u8>, DynamicImage, ImageInfo)> {
    decode(read_image(path)?)
}

fn decode(bytes: Vec<u8>) -> Result<(Vec<u8>, DynamicImage, ImageInfo)> {
    if let Some(format) = heif_format(&bytes) {
        let image = system_codec::decode(&bytes, format)?;
        let info = info(&image, bytes.len(), format);
        return Ok((bytes, image, info));
    }
    let reader = reader(&bytes)?;
    let format = match reader.format() {
        Some(ImageFormat::Jpeg) => "jpeg",
        Some(ImageFormat::Png) => "png",
        Some(ImageFormat::WebP) => "webp",
        Some(ImageFormat::Gif) => "gif",
        Some(ImageFormat::Tiff) => "tiff",
        Some(ImageFormat::Avif) => "avif",
        _ => return Err(problem("Unsupported or unrecognized image")),
    };
    let image = reader.decode().map_err(problem)?;
    let info = info(&image, bytes.len(), format);
    Ok((bytes, image, info))
}

fn info(image: &DynamicImage, size: usize, format: &str) -> ImageInfo {
    ImageInfo {
        width: image.width(),
        height: image.height(),
        size,
        format: format.to_owned(),
    }
}

fn item(path: PathBuf, outcome: Result<(ImageInfo, PathBuf)>) -> Item {
    match outcome {
        Ok((info, output)) => Item {
            path,
            info: Some(info),
            error: None,
            output: (!output.as_os_str().is_empty()).then_some(output),
        },
        Err(error) => Item {
            path,
            info: None,
            error: Some(error.message),
            output: None,
        },
    }
}

pub(super) fn scan(input: Paths) -> Result<Vec<Item>> {
    let mut items = list(input)?;
    for row in &mut items {
        if row.error.is_none() {
            let outcome = load(&row.path).map(|(_, _, info)| (info, PathBuf::new()));
            *row = item(row.path.clone(), outcome);
        }
    }
    Ok(items)
}

pub(super) fn list(input: Paths) -> Result<Vec<Item>> {
    let mut stack: Vec<_> = input.paths.into_iter().rev().collect();
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    while let Some(path) = stack.pop() {
        if seen.len() >= 100_000 || items.len() >= 5_000 {
            items.push(item(
                path,
                Err(problem("Image scan reached its item limit")),
            ));
            break;
        }
        if path.is_symlink() {
            items.push(item(
                path,
                Err(problem("Select the original instead of a symbolic link")),
            ));
            continue;
        }
        let path = match path.canonicalize() {
            Ok(path) => path,
            Err(error) => {
                items.push(item(path, Err(error.into())));
                continue;
            }
        };
        if !seen.insert(path.clone()) {
            continue;
        }
        if path.is_dir() {
            match fs::read_dir(&path) {
                Ok(entries) => {
                    let mut children = Vec::new();
                    for entry in entries {
                        match entry {
                            Ok(entry) => match entry.file_type() {
                                Ok(kind) if kind.is_file() || kind.is_dir() => {
                                    children.push(entry.path())
                                }
                                Ok(_) => (),
                                Err(error) => items.push(item(entry.path(), Err(error.into()))),
                            },
                            Err(error) => items.push(item(path.clone(), Err(error.into()))),
                        }
                    }
                    children.sort_unstable_by(|a, b| b.cmp(a));
                    stack.extend(children);
                }
                Err(error) => items.push(item(path, Err(error.into()))),
            }
        } else if suffix(&path).is_some() {
            items.push(Item {
                path,
                info: None,
                error: None,
                output: None,
            });
        }
    }
    Ok(items)
}

fn preview_data(image: &DynamicImage) -> Result<String> {
    // Preserve detail on wide displays without sending full-sized files over the bridge.
    for (width, height) in [(2400, 1440), (1200, 720), (600, 400)] {
        let small = (image.width() > width || image.height() > height)
            .then(|| image.thumbnail(width, height));
        let bytes = encode(small.as_ref().unwrap_or(image), "png", &Value::Null)?;
        if bytes.len() <= 1024 * 1024 {
            return Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)));
        }
    }
    Err(problem("Image preview exceeds the transfer limit"))
}

fn render_preview(input: PreviewInput) -> Result<(Preview, Vec<u8>)> {
    let (bytes, original, metadata) = load(&input.path)?;
    let config = parse_config(&input.config)?;
    let (format, config) = match input.kind.as_str() {
        "basic" => (
            optional_format(&config)?
                .unwrap_or(&metadata.format)
                .to_owned(),
            config,
        ),
        "compress" if ["jpeg", "png", "webp", "avif"].contains(&input.format.as_str()) => {
            let mut preview_config = serde_json::json!({"compressOpen":config["compressOpen"]});
            preview_config[&input.format] = config[&input.format].clone();
            (input.format, preview_config)
        }
        "effects" => {
            let mut config = config;
            for key in ["width", "height", "watermark", "texture"] {
                config[key] = Value::Null;
            }
            ("png".to_owned(), config)
        }
        "watermark" | "texture" => (
            "png".to_owned(),
            serde_json::json!({input.kind.clone(): config[&input.kind]}),
        ),
        _ => return Err(problem("Invalid image preview")),
    };
    let before = preview_data(&original)?;
    let result = transform(
        original,
        &config,
        matches!(format.as_str(), "jpeg" | "jpg")
            || (input.kind == "effects" && config["format"] == "jpeg"),
    )?;
    let encoded = codec::encode_source(&result, &format, &config, &bytes)?;
    let after = if matches!(format.as_str(), "avif" | "heif") {
        preview_data(&system_codec::decode(&encoded, &format)?)?
    } else {
        preview_data(&reader(&encoded)?.decode().map_err(problem)?)?
    };
    Ok((
        Preview {
            original: metadata,
            result: info(&result, encoded.len(), &format),
            before,
            after,
            preview_id: String::new(),
        },
        encoded,
    ))
}

fn parse_config(encoded: &str) -> Result<Value> {
    if encoded.len() > 65_536 {
        return Err(problem("Image settings exceed the size limit"));
    }
    let value: Value = serde_json::from_str(encoded).map_err(problem)?;
    if !value.is_object() {
        return Err(problem("Expected image settings"));
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
