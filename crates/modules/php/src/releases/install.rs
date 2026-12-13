use super::*;
use flyenv_core::download::{InstallContext, client, network, runtime};
use flyenv_platform::command;
use flyenv_shared::archive::{Format, unpack};
use std::{io::Read, process::Command};
use tempfile::TempDir;

const LIMIT: u64 = 128 * 1024 * 1024;

pub(super) struct Archive {
    url: String,
    local: PathBuf,
    digest: PathBuf,
    pub(super) scratch: PathBuf,
    executable: &'static str,
}

impl Archive {
    fn new(cache: &Path, stage: &TempDir, version: &str, executable: &'static str) -> Self {
        let suffix = if executable == FPM { "" } else { "-cli" };
        let name = format!("static-php-{version}{suffix}.tar.gz");
        let mut src = url(version);
        if executable == CLI {
            src = src.replacen("-fpm-", "-cli-", 1);
        }
        Self {
            url: src,
            local: cache.join(&name),
            digest: cache.join(format!("{name}.sha256")),
            scratch: stage.path().join(name),
            executable,
        }
    }

    // Extract only the worker's own copy, never reopen the mutable cache.
    fn cached(&self, ctx: &InstallContext, cache: &Path) -> Result<String> {
        let expected = import_config(&checked_private_file(&self.digest, cache)?)?;
        let mut input = fs::File::open(checked_private_file(&self.local, cache)?)?;
        let mut output = fs::File::create_new(&self.scratch)?;
        let mut hash = Sha256::new();
        let mut buf = [0; 65536];
        let mut total = 0u64;
        loop {
            ctx.ensure_active()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > LIMIT {
                return Err(Error::new("size", "PHP archive too large"));
            }
            hash.update(&buf[..n]);
            output.write_all(&buf[..n])?;
        }
        let digest = format!("{:x}", hash.finalize());
        if digest != expected.trim() {
            return Err(Error::new("checksum", "PHP cache changed"));
        }
        Ok(digest)
    }

    fn save(&self, digest: &str, stage: &TempDir) -> Result<()> {
        let mut file = tempfile::NamedTempFile::new_in(stage.path())?;
        file.write_all(digest.as_bytes())?;
        fs::rename(&self.scratch, &self.local)?;
        file.persist(&self.digest).map_err(|e| e.error)?;
        Ok(())
    }

    fn extract(&self, ctx: &InstallContext, stage: &TempDir, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let tree = unpack(&self.scratch, stage, Format::TarGz)?;
        let (directory, name) = self.executable.split_once('/').ok_or_else(changed)?;
        let src = checked_private_file(&tree.path().join(name), tree.path())?;
        let root = stage.path().join("php");
        fs::create_dir_all(root.join(directory))?;
        let bin = root.join(self.executable);
        fs::rename(src, &bin)?;
        ctx.ensure_active()?;
        let out = command::command_output(
            Command::new(&bin)
                .args(["-n", "-v"])
                .current_dir(&root)
                .env("PHP_INI_SCAN_DIR", ""),
            Duration::from_secs(5),
        )?;
        let kind = if self.executable == FPM {
            "fpm-fcgi"
        } else {
            "cli"
        };
        let expected = format!("PHP {version} ({kind})");
        if !out.status.success() || !out.stdout.starts_with(expected.as_bytes()) {
            return Err(Error::new("version", format!("Expected {expected}")));
        }
        Ok(())
    }
}

fn cached_pair(
    ctx: &InstallContext,
    cache: &Path,
    version: &str,
) -> Result<(TempDir, [String; 2])> {
    let stage = ctx.staging()?;
    let [fpm, cli] = [FPM, CLI].map(|exe| Archive::new(cache, &stage, version, exe));
    // Do not probe or execute one half of an incomplete cache.
    checked_private_file(&cli.local, cache)?;
    checked_private_file(&cli.digest, cache)?;
    let digests = [fpm.cached(ctx, cache)?, cli.cached(ctx, cache)?];
    for part in [fpm, cli] {
        part.extract(ctx, &stage, version)?;
    }
    Ok((stage, digests))
}

fn fetch(ctx: &InstallContext, archives: &[Archive; 2]) -> Result<[Result<String>; 2]> {
    let client = client()?;
    let requests = archives.each_ref().map(|part| async {
        let response = client.get(&part.url).send().await.map_err(network)?;
        if response.url().as_str() != part.url
            && response.url().as_str() != part.url.replacen("https://dl.", "https://files.", 1)
        {
            return Err(Error::new("source", "Unexpected PHP archive redirect"));
        }
        Ok(response)
    });
    let paths = archives.each_ref().map(|a| a.scratch.as_path());
    runtime()?.block_on(ctx.write_pair(requests, paths, LIMIT))
}

fn download(
    ctx: &InstallContext,
    cache: &Path,
    version: &str,
    validate: &impl Fn() -> Result<()>,
    fetch: impl FnOnce(&InstallContext, &[Archive; 2]) -> Result<[Result<String>; 2]>,
) -> Result<(TempDir, [String; 2])> {
    let stage = ctx.staging()?;
    let archives = [FPM, CLI].map(|exe| Archive::new(cache, &stage, version, exe));
    let results = fetch(ctx, &archives)?;
    let finish = |part: &Archive, result: Result<String>| -> Result<String> {
        let digest = result?;
        part.extract(ctx, &stage, version)?;
        validate()?;
        part.save(&digest, &stage)?;
        Ok(digest)
    };
    let [a, b] = results;
    let first = finish(&archives[0], a);
    let second = finish(&archives[1], b);
    ctx.ensure_active()?;
    Ok((stage, [first?, second?]))
}

pub(super) fn pair(
    ctx: &InstallContext,
    cache: &Path,
    version: &str,
    validate: impl Fn() -> Result<()>,
) -> Result<()> {
    pair_with(ctx, cache, version, validate, fetch)
}

pub(super) fn pair_with(
    ctx: &InstallContext,
    cache: &Path,
    version: &str,
    validate: impl Fn() -> Result<()>,
    fetch: impl FnOnce(&InstallContext, &[Archive; 2]) -> Result<[Result<String>; 2]>,
) -> Result<()> {
    let (stage, digests) = cached_pair(ctx, cache, version).or_else(|_| {
        validate()?;
        download(ctx, cache, version, &validate, fetch)
    })?;
    ctx.installing()?;
    let root = stage.path().join("php");
    ownership::record(&root, version, digests)?;
    validate()?;
    ctx.publish(stage, &root)
}
