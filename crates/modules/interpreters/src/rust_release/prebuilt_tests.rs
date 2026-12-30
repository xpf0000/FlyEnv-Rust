use super::*;
use flyenv_core::download::{Transfer, TransferState};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Arc,
    time::Instant,
};

/// Exercise the actual prefixed archive reader and installer. Avoid the
/// catalog's automatic network fallback for deliberately malformed packages.
fn extract(edit: impl FnOnce(&Path) -> io::Result<()>, success: bool) -> Result<()> {
    const VERSION: &str = "1.85.0";
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let prefix = basename(VERSION, NATIVE);
    let input = root.join(&prefix);
    fs::create_dir_all(input.join("bin"))?;
    for file in ["bin/rustc", "bin/cargo"] {
        let path = input.join(file);
        fs::write(&path, "#!/bin/sh\nexit 0\n")?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    edit(&input)?;
    let archive = root.join("test.tar.xz");
    assert!(
        Command::new("/usr/bin/tar")
            .env("LC_ALL", "C")
            .env("COPYFILE_DISABLE", "1")
            .arg("-cJf")
            .arg(&archive)
            .arg("-C")
            .arg(&root)
            .arg(prefix)
            .status()?
            .success()
    );
    let transfer = Arc::new(Transfer::default());
    let destination = root.join("published");
    transfer.start(VERSION, &destination, move |ctx| {
        let stage = ctx.staging()?;
        let tree = RustRelease::extract_source(
            ctx,
            &archive,
            &stage,
            VERSION,
            &RustRelease::url(VERSION),
        )?;
        let root = RustRelease::root(tree.path(), VERSION);
        checked_private_file(&root.join(RustRelease::EXECUTABLE), &root)?;
        RustRelease::verify(ctx, &root, VERSION)?;
        ctx.publish(stage, &root)
    })?;
    let start = Instant::now();
    let terminal = loop {
        let status = transfer.snapshot()?;
        if matches!(
            status.state,
            TransferState::Installed | TransferState::Error
        ) {
            break status;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{status:?}");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(
        terminal.state == TransferState::Installed,
        success,
        "{terminal:?}"
    );
    assert_eq!(destination.exists(), success);
    if success {
        for file in ["bin/rustc", "bin/cargo"] {
            assert_eq!(
                fs::read(input.join(file))?,
                fs::read(destination.join(file))?
            );
        }
        assert!(!destination.join("install.sh").exists());
    }
    Ok(())
}

#[test]
fn already_laid_out_distribution_without_install_script_is_usable() -> Result<()> {
    extract(|_| Ok(()), true)
}

#[test]
fn incomplete_tree_and_invalid_or_failing_script_cannot_bypass_installation() -> Result<()> {
    for name in ["bin/cargo", "bin/rustc"] {
        extract(|root| fs::remove_file(root.join(name)), false)?;
    }
    extract(
        |root| fs::set_permissions(root.join("bin/cargo"), fs::Permissions::from_mode(0o600)),
        false,
    )?;
    extract(|root| fs::create_dir(root.join("install.sh")), false)?;
    extract(|root| symlink("absent", root.join("install.sh")), false)?;
    extract(
        |root| fs::write(root.join("install.sh"), "exit 11\n"),
        false,
    )
}
