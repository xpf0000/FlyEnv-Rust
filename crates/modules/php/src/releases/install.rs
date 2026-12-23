use super::*;
use flyenv_core::download::{InstallContext, client, network, runtime};
use flyenv_shared::archive::{Format, unpack};
use std::io::{Read, Write};
use tempfile::TempDir;

pub(super) struct Archive {
    url: String,
    local: PathBuf,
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
            scratch: stage.path().join(name),
            executable,
        }
    }

    // Extract only the worker's own copy, never reopen the mutable cache.
    fn cached(&self, ctx: &InstallContext, cache: &Path) -> Result<()> {
        let mut input = fs::File::open(checked_private_file(&self.local, cache)?)?;
        let mut output = fs::File::create_new(&self.scratch)?;
        let mut buf = [0; 65536];
        loop {
            ctx.ensure_active()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            output.write_all(&buf[..n])?;
        }
        Ok(())
    }

    fn save(&self) -> Result<()> {
        fs::rename(&self.scratch, &self.local)?;
        Ok(())
    }

    fn extract(&self, ctx: &InstallContext, stage: &TempDir, _version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let tree = unpack(&self.scratch, stage, Format::TarGz)?;
        let (directory, name) = self.executable.split_once('/').ok_or_else(changed)?;
        let src = checked_private_file(&tree.path().join(name), tree.path())?;
        let root = stage.path().join("php");
        fs::create_dir_all(root.join(directory))?;
        let bin = root.join(self.executable);
        fs::rename(src, &bin)?;
        ctx.ensure_active()
    }
}

fn cached_pair(ctx: &InstallContext, cache: &Path, version: &str) -> Result<TempDir> {
    let stage = ctx.staging()?;
    let [fpm, cli] = [FPM, CLI].map(|exe| Archive::new(cache, &stage, version, exe));
    // Do not unpack one half of an incomplete cache.
    checked_private_file(&cli.local, cache)?;
    fpm.cached(ctx, cache)?;
    cli.cached(ctx, cache)?;
    for part in [fpm, cli] {
        part.extract(ctx, &stage, version)?;
    }
    Ok(stage)
}

fn fetch(ctx: &InstallContext, archives: &[Archive; 2]) -> Result<[Result<()>; 2]> {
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
    runtime()?.block_on(ctx.write_pair(requests, paths))
}

fn download(
    ctx: &InstallContext,
    cache: &Path,
    version: &str,
    validate: &impl Fn() -> Result<()>,
    fetch: impl FnOnce(&InstallContext, &[Archive; 2]) -> Result<[Result<()>; 2]>,
) -> Result<TempDir> {
    let stage = ctx.staging()?;
    let archives = [FPM, CLI].map(|exe| Archive::new(cache, &stage, version, exe));
    let results = fetch(ctx, &archives)?;
    let finish = |part: &Archive, result: Result<()>| -> Result<()> {
        result?;
        part.extract(ctx, &stage, version)?;
        validate()?;
        part.save()
    };
    let [a, b] = results;
    let first = finish(&archives[0], a);
    let second = finish(&archives[1], b);
    ctx.ensure_active()?;
    first?;
    second?;
    Ok(stage)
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
    fetch: impl FnOnce(&InstallContext, &[Archive; 2]) -> Result<[Result<()>; 2]>,
) -> Result<()> {
    let stage = cached_pair(ctx, cache, version).or_else(|_| {
        validate()?;
        download(ctx, cache, version, &validate, fetch)
    })?;
    ctx.installing()?;
    let root = stage.path().join("php");
    ownership::record(&root, version)?;
    validate()?;
    ctx.publish(stage, &root)
}
