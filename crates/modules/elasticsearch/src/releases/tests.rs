use super::*;
use flyenv_core::download::{Transfer, TransferState};
use std::{
    os::unix::fs::{PermissionsExt, symlink},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const VERSION: &str = "9.4.4";
const LINK: &str = "../java.base/LICENSE";

fn publish_fixture(edit: impl FnOnce(&Path, &Path) -> Result<()>, succeeds: bool) -> Result<()> {
    let fixture = tempfile::tempdir()?;
    let base = fixture.path().canonicalize()?;
    let name = format!("elasticsearch-{VERSION}");
    let root = base.join(&name);
    let jdk = if cfg!(target_os = "macos") {
        "jdk.app/Contents/Home"
    } else {
        "jdk"
    };
    let home = root.join(jdk);
    for dir in [
        root.join("bin"),
        root.join("lib"),
        home.join("bin"),
        home.join("legal/java.base"),
        home.join("legal/java.xml"),
    ] {
        fs::create_dir_all(dir)?;
    }
    let license = home.join("legal/java.base/LICENSE");
    let alias = Path::new(jdk).join("legal/java.xml/LICENSE");
    for file in [
        root.join("bin/elasticsearch"),
        root.join("bin/elasticsearch-env"),
        root.join("lib/elasticsearch-9.4.4.jar"),
        home.join("bin/java"),
        license.clone(),
    ] {
        fs::write(&file, b"fixture")?;
    }
    fs::set_permissions(
        root.join("bin/elasticsearch"),
        fs::Permissions::from_mode(0o755),
    )?;
    edit(&license, &root.join(&alias))?;
    let archive = base.join("bundle.tar.gz");
    assert!(
        Command::new("/usr/bin/tar")
            .current_dir(&base)
            .env("COPYFILE_DISABLE", "1")
            .args(["-czf", "bundle.tar.gz", &name])
            .status()?
            .success()
    );

    // Run the real publisher directly, without the download retry for a bad cache.
    let transfer = Arc::new(Transfer::default());
    let destination = base.join("installed");
    transfer.start(VERSION, &destination, move |ctx| {
        let staging = ctx.staging()?;
        let tree = Release::extract(ctx, &archive, &staging, VERSION)?;
        let dist = Release::root(tree.path(), VERSION);
        Release::verify(ctx, &dist, VERSION)?;
        ctx.publish(staging, &dist)
    })?;
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let progress = transfer.snapshot()?;
        if matches!(
            progress.state,
            TransferState::Installed | TransferState::Error
        ) {
            assert_eq!(
                progress.state == TransferState::Installed,
                succeeds,
                "{progress:?}"
            );
            break;
        }
        assert!(Instant::now() < deadline, "{progress:?}");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(destination.exists(), succeeds);
    for entry in fs::read_dir(&base)? {
        let name = entry?.file_name();
        assert!(
            !name.to_string_lossy().starts_with(".transfer-"),
            "{name:?}"
        );
    }
    if succeeds {
        let published = destination.join(alias);
        assert_eq!(fs::read_link(&published)?, Path::new(LINK));
        assert_eq!(fs::read(published)?, b"fixture");
        assert_ne!(
            fs::metadata(destination.join("bin/elasticsearch"))?
                .permissions()
                .mode()
                & 0o111,
            0
        );
    }
    Ok(())
}

#[test]
fn unix_release_keeps_the_bundled_jdk_and_relative_license() -> Result<()> {
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    assert_eq!(
        Release::url(VERSION),
        format!(
            "https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-9.4.4-{os}-{arch}.tar.gz"
        )
    );
    publish_fixture(|_, alias| Ok(symlink(LINK, alias)?), true)
}

#[test]
fn rejected_jdk_aliases_leave_no_published_or_staged_tree() -> Result<()> {
    publish_fixture(|_, alias| Ok(symlink("../java.base/other", alias)?), false)?;
    publish_fixture(
        |license, alias| {
            fs::remove_file(license)?;
            Ok(symlink(LINK, alias)?)
        },
        false,
    )?;
    publish_fixture(|license, alias| Ok(fs::hard_link(license, alias)?), false)
}
