use super::{
    package::{self, Package},
    *,
};
use flyenv_core::files::checked_private_file;
use std::process::Command;

pub(super) fn desktop(pkg: &Package, owner: &ManagedDirectory, data: &Path, port: u16) -> Command {
    let mut cmd = package::command(&pkg.python, &owner.path);
    cmd.current_dir(&pkg.directory)
        .env("FLYENV_PGADMIN_PORT", port.to_string())
        .env("FLYENV_PGADMIN_DATA", data)
        .env("FLYENV_PGADMIN_LOG", owner.path.join("log"));
    cmd
}
pub(super) fn prepare(
    pkg: &Package,
    owner: &ManagedDirectory,
    port: u16,
    check: &dyn Fn() -> Result<()>,
) -> Result<()> {
    let root = &owner.path;
    package::store(
        &pkg.directory.join("config_local.py"),
        include_bytes!("config_local.py"),
    )?;
    let script = root.join("desktop.py");
    package::store(&script, include_bytes!("desktop.py"))?;
    let data = root.join("data");
    let invoke = |dir: &Path, mode: &str| {
        package::run(
            desktop(pkg, owner, dir, 5050)
                .arg(&script)
                .arg(mode)
                .arg(&pkg.directory)
                .arg(port.to_string()),
            90,
            "Verify pgAdmin desktop registration",
            check,
        )
    };
    if data.try_exists()? || data.is_symlink() {
        if data.canonicalize()? != data {
            return Err(Error::new("ownership", "Unexpected pgAdmin data directory"));
        }
        for name in ["pgadmin4.db", "flyenv-registration.json"] {
            checked_private_file(&data.join(name), &data).map_err(|_| Error::new("registration","Existing pgAdmin data lacks its verified desktop registration; preserved for recovery"))?;
        }
        for name in ["pgadmin4.db-wal", "pgadmin4.db-shm", "pgadmin4.db-journal"] {
            let file = data.join(name);
            if file.try_exists()? || file.is_symlink() {
                checked_private_file(&file, &data)?;
            }
        }
        invoke(&data, "reconcile")?;
        return Ok(());
    }
    let stage = tempfile::Builder::new()
        .prefix("database-")
        .tempdir_in(root)?;
    let setup = pkg.directory.join("setup.py");
    package::run(
        desktop(pkg, owner, stage.path(), 5050)
            .arg(&setup)
            .arg("setup-db"),
        100,
        "Initialize pgAdmin database",
        check,
    )?;
    invoke(stage.path(), "create")?;
    let servers = stage.path().join("servers.json");
    let json = serde_json::json!({"Servers":{"1":{"Name":"FlyEnv PostgreSQL","Group":"Servers","Host":"127.0.0.1","Port":port,"MaintenanceDB":"postgres","Username":"root","SSLMode":"prefer"}}});
    package::store(&servers, json.to_string().as_bytes())?;
    package::run(
        desktop(pkg, owner, stage.path(), 5050)
            .arg(&setup)
            .arg("load-servers")
            .arg(&servers),
        90,
        "Load private PostgreSQL registration",
        check,
    )?;
    invoke(stage.path(), "record")?;
    check()?;
    fs::rename(stage.path(), data)?;
    Ok(())
}
