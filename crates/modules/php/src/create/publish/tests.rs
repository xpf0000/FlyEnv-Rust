use super::*;
use std::{
    fs,
    os::unix::fs::{MetadataExt, symlink},
};

fn finish(path: &Path, framework: &str) -> Result<()> {
    Plan::capture(&super::super::Folder::read(path)?, framework)?.finish()
}
fn wordpress(path: &Path, version: &str) -> Result<()> {
    write_wordpress(&super::super::Folder::read(path)?, version)
}
fn workspace() -> Result<(tempfile::TempDir, PathBuf, PathBuf)> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().canonicalize()?.join("PHP site");
    let stage = dir.join(STAGING);
    fs::create_dir_all(&stage)?;
    Ok((temp, dir, stage))
}

#[test]
fn original_directory_regression_includes_dotfiles_symlinks_and_merged_directories() -> Result<()> {
    let (_temp, dir, stage) = workspace()?;
    fs::create_dir_all(stage.join("vendor/composer"))?;
    fs::create_dir(dir.join("vendor"))?;
    fs::write(dir.join("vendor/existing.txt"), "existing")?;
    fs::write(stage.join("vendor/composer/installed.json"), "{}")?;
    fs::write(stage.join(".env"), "APP_ENV=local\n")?;
    fs::write(stage.join(".gitignore"), "/vendor\n")?;
    symlink(".env", stage.join(".env-link"))?;
    symlink("missing", stage.join("dangling"))?;
    finish(&dir, "laravel")?;
    assert!(!stage.exists());
    assert_eq!(fs::read(dir.join("vendor/existing.txt"))?, b"existing");
    assert_eq!(fs::read(dir.join("vendor/composer/installed.json"))?, b"{}");
    assert_eq!(fs::read(dir.join(".env"))?, b"APP_ENV=local\n");
    assert_eq!(fs::read(dir.join(".gitignore"))?, b"/vendor\n");
    assert_eq!(fs::read_link(dir.join(".env-link"))?, Path::new(".env"));
    assert_eq!(fs::read_link(dir.join("dangling"))?, Path::new("missing"));
    Ok(())
}

#[test]
fn collisions_leave_both_files_and_partial_results_available_for_retry() -> Result<()> {
    for relative in [".env", "vendor/existing"] {
        let (_temp, dir, stage) = workspace()?;
        let old = dir.join(relative);
        let new = stage.join(relative);
        fs::create_dir_all(old.parent().unwrap())?;
        fs::create_dir_all(new.parent().unwrap())?;
        fs::write(&old, "production")?;
        fs::write(&new, "local")?;
        fs::write(stage.join(".before"), "published")?;
        let error = finish(&dir, "symfony").unwrap_err();
        assert_eq!(error.code, "conflict");
        assert!(error.message.contains(relative));
        assert_eq!(fs::read(&old)?, b"production");
        assert_eq!(fs::read(&new)?, b"local");
        assert_eq!(fs::read(dir.join(".before"))?, b"published");
        fs::rename(&old, dir.join("saved"))?;
        finish(&dir, "symfony")?;
        assert!(!stage.exists());
        assert_eq!(fs::read(&old)?, b"local");
        assert_eq!(fs::read(dir.join("saved"))?, b"production");
    }
    Ok(())
}

#[test]
fn missing_linked_or_self_referencing_stage_cannot_publish() -> Result<()> {
    let (temp, dir, stage) = workspace()?;
    fs::remove_dir(&stage)?;
    assert_eq!(finish(&dir, "laravel").unwrap_err().code, "missing");
    assert!(!dir.join(".env").exists());
    let external = temp.path().join("outside");
    fs::create_dir(&external)?;
    fs::write(external.join("marker"), "keep")?;
    symlink(&external, &stage)?;
    assert!(finish(&dir, "laravel").is_err());
    assert!(stage.is_symlink());
    assert_eq!(fs::read(external.join("marker"))?, b"keep");
    fs::remove_file(&stage)?;
    fs::create_dir_all(stage.join(STAGING))?;
    assert!(finish(&dir, "laravel").is_err());
    assert!(stage.join(STAGING).is_dir());
    Ok(())
}

#[test]
fn never_descend_through_nested_destination_links_or_replaced_directories() -> Result<()> {
    let (temp, dir, stage) = workspace()?;
    let outside = temp.path().join("external");
    fs::create_dir(&outside)?;
    fs::create_dir(dir.join("vendor"))?;
    symlink(&outside, dir.join("vendor/example"))?;
    fs::create_dir_all(stage.join("vendor/example"))?;
    fs::write(stage.join("vendor/example/marker"), "local")?;
    assert_eq!(finish(&dir, "slim").unwrap_err().code, "conflict");
    assert!(!outside.join("marker").exists());
    assert_eq!(fs::read(stage.join("vendor/example/marker"))?, b"local");

    let held = Directory::selected(&dir)?;
    fs::rename(&dir, temp.path().join("renamed"))?;
    fs::create_dir(&dir)?;
    assert!(create(&held, OsStr::new("late"), b"x").is_err());
    assert!(!dir.join("late").exists());
    assert!(!temp.path().join("renamed/late").exists());
    Ok(())
}

#[test]
fn laravel_only_supplies_a_missing_environment() -> Result<()> {
    let (temp, dir, stage) = workspace()?;
    let env = dir.join(".env");
    finish(&dir, "slim")?;
    assert!(!env.exists());
    fs::create_dir(&stage)?;
    finish(&dir, "laravel")?;
    let value = fs::read_to_string(&env)?;
    let key = value.strip_prefix("APP_DEBUG=true\nAPP_KEY=").unwrap();
    assert_eq!(key.len(), 32);
    assert!(key.bytes().all(|c| c.is_ascii_hexdigit()));
    fs::create_dir(&stage)?;
    finish(&dir, "laravel")?;
    assert_eq!(fs::read_to_string(&env)?, value);
    fs::remove_file(&env)?;
    let external = temp.path().join("missing");
    symlink(&external, &env)?;
    fs::create_dir(&stage)?;
    finish(&dir, "laravel")?;
    assert!(env.is_symlink());
    assert!(!external.exists());
    Ok(())
}

#[test]
fn wordpress_allows_only_exact_retry_and_never_overwrites_a_manifest() -> Result<()> {
    let (temp, dir, _stage) = workspace()?;
    let manifest = dir.join("composer.json");
    wordpress(&dir, "6.*")?;
    let contents = fs::read_to_string(&manifest)?;
    assert_eq!(
        contents,
        concat!(
            "{\n  \"require\": {\n    \"johnpbloch/wordpress\": \"6.*\"\n  },\n",
            "  \"config\": {\n    \"allow-plugins\": {\n",
            "      \"johnpbloch/wordpress-core-installer\": true\n    }\n  }\n}\n"
        )
    );
    let inode = manifest.metadata()?.ino();
    wordpress(&dir, "6.*")?;
    assert_eq!(manifest.metadata()?.ino(), inode);
    assert_eq!(wordpress(&dir, "5.*").unwrap_err().code, "conflict");
    assert_eq!(fs::read_to_string(&manifest)?, contents);
    fs::write(&manifest, "different")?;
    assert_eq!(wordpress(&dir, "*").unwrap_err().code, "conflict");
    assert_eq!(fs::read(&manifest)?, b"different");
    fs::remove_file(&manifest)?;
    let outside = temp.path().join("external");
    fs::write(&outside, &contents)?;
    symlink(&outside, &manifest)?;
    assert_eq!(wordpress(&dir, "6.*").unwrap_err().code, "conflict");
    assert!(manifest.is_symlink());
    assert_eq!(fs::read_to_string(&outside)?, contents);
    Ok(())
}

#[test]
fn late_file_wins_over_new_manifest_without_temp_leaks() -> Result<()> {
    let (_temp, dir, _stage) = workspace()?;
    let root = Directory::selected(&dir)?;
    fs::write(dir.join("composer.json"), "created concurrently")?;
    assert!(create(&root, OsStr::new("composer.json"), b"not published").is_err());
    assert_eq!(
        fs::read(dir.join("composer.json"))?,
        b"created concurrently"
    );
    assert_eq!(fs::read_dir(dir)?.count(), 2);
    Ok(())
}
