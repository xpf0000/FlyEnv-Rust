use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
};
use flyenv_shared::directory_batch::DirectoryBatch;
use sha2::Digest;

fn valid_version(value: &str) -> bool {
    value.split('.').count() == 3
        && value.split('.').all(|p| {
            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u32>().is_ok()
        })
}
#[derive(Clone)]
pub(super) struct Install {
    pub bin: PathBuf,
    pub ctl: PathBuf,
    pub plugins: PathBuf,
    pub erl: PathBuf,
    pub epmd: PathBuf,
    pub version: String,
    fingerprints: Vec<(PathBuf, Fingerprint)>,
}
impl Install {
    fn discover(bin: &Path, root: &Path) -> Result<Self> {
        let scripts = bin
            .parent()
            .ok_or_else(|| Error::new("selection", "Missing RabbitMQ scripts"))?;
        let ctl = scripts.join("rabbitmqctl").canonicalize()?;
        let plugins = root.join("plugins").canonicalize()?;
        if !plugins.is_dir() || !ctl.starts_with(root) {
            return Err(Error::new("selection", "Incomplete RabbitMQ distribution"));
        }
        use std::io::Read;
        let mut wrapper = Vec::new();
        fs::File::open(bin)?.take(2048).read_to_end(&mut wrapper)?;
        let text = String::from_utf8_lossy(&wrapper);
        let configured = text
            .lines()
            .find_map(|line| {
                line.strip_prefix("PATH=\"")?
                    .split_once(":")?
                    .0
                    .strip_prefix("/")
            })
            .map(|v| Path::new("/").join(v));
        let dirs = configured
            .into_iter()
            .chain(std::env::var_os("ERLANG_HOME").map(|p| PathBuf::from(p).join("bin")))
            .chain(
                std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                    .collect::<Vec<_>>(),
            );
        let dir = dirs
            .filter(|d| d.is_absolute())
            .find(|d| ["erl", "epmd"].iter().all(|n| d.join(n).is_file()))
            .ok_or_else(|| Error::new("erlang", "Erlang runtime and EPMD are required"))?;
        let erl = dir.join("erl");
        let epmd = dir.join("epmd");
        let mut files = vec![bin.to_owned(), ctl.clone(), erl.clone(), epmd.clone()];
        for n in [
            "rabbitmq-server",
            "rabbitmqctl",
            "rabbitmq-env",
            "rabbitmq-defaults",
        ] {
            let p = root.join("libexec").join(n);
            if p.is_file() {
                files.push(p)
            }
        }
        for entry in fs::read_dir(&plugins)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with("rabbit-") {
                let app = entry.path().join("ebin/rabbit.app");
                if app.is_file() {
                    files.push(app);
                }
            }
        }
        files.sort();
        files.dedup();
        let fingerprints = files
            .into_iter()
            .map(|p| Fingerprint::read(&p).map(|f| (p, f)))
            .collect::<std::io::Result<_>>()?;
        Ok(Self {
            bin: bin.into(),
            ctl,
            plugins,
            erl,
            epmd,
            version: String::new(),
            fingerprints,
        })
    }
    pub fn path(&self) -> std::ffi::OsString {
        std::env::join_paths(
            [
                self.erl.parent(),
                self.bin.parent(),
                Some(Path::new("/usr/bin")),
                Some(Path::new("/bin")),
            ]
            .into_iter()
            .flatten(),
        )
        .unwrap_or_default()
    }
    pub fn recheck(&self) -> Result<()> {
        if self.bin.canonicalize().ok().as_ref() != Some(&self.bin)
            || !self.plugins.is_dir()
            || self
                .fingerprints
                .iter()
                .any(|(p, f)| Fingerprint::read(p).ok().as_ref() != Some(f))
        {
            return Err(Error::new(
                "selection",
                "RabbitMQ or Erlang changed; refresh installed versions",
            ));
        }
        Ok(())
    }
}
impl InstallationProvider for RabbitMQModule {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }
    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let layout = DiscoveryLayout {
            name: "rabbitmq-server",
            formula: "rabbitmq",
            alternatives: &[],
            system_roots: &[(Path::new("/opt/local/lib/rabbitmq"), "MacPorts")],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            let version = (|| {
                let mut install = Install::discover(&c.bin, &c.install_dir)?;
                let rule = format!(
                    "rabbitmq/cli-and-runtime/1/{:x}",
                    sha2::Sha256::digest(
                        serde_json::to_vec(&install.fingerprints).map_err(std::io::Error::other)?
                    )
                );
                let (_, version) = self.cache.probe(
                    &install.ctl,
                    "rabbitmq/paired-runtime/1",
                    || permit.check(),
                    |(signature, version): &(String, String)| {
                        signature == &rule && valid_version(version)
                    },
                    |_| {
                        let work = tempfile::tempdir_in(
                            self.owner.create_subdirectory(Path::new("runtime"))?,
                        )?;
                        let env_file = work.path().join("env.conf");
                        fs::File::create(&env_file)?;
                        let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
                            .local_addr()?
                            .port();
                        let mut epmd = std::process::Command::new(&install.epmd);
                        epmd.env_clear()
                            .current_dir(work.path())
                            .env("HOME", work.path())
                            .env("PATH", install.path());
                        let log = fs::File::create(work.path().join("epmd.log"))?;
                        let _epmd = launch::Registry::launch(
                            epmd,
                            port,
                            work.path(),
                            log.try_clone()?,
                            log,
                        )?;
                        let mut cmd = std::process::Command::new(&install.ctl);
                        cmd.env_clear()
                            .current_dir(work.path())
                            .env("HOME", work.path())
                            .env("TMPDIR", work.path())
                            .env("PATH", install.path())
                            .env("RABBITMQ_CONF_ENV_FILE", env_file)
                            .env("ERL_EPMD_PORT", port.to_string())
                            .env("ERL_EPMD_ADDRESS", "127.0.0.1")
                            .env("RABBITMQ_CTL_ERL_ARGS", "+S 1:1 +A 1 -start_epmd false")
                            .env("ERL_CRASH_DUMP_SECONDS", "0")
                            .arg("version");
                        let out =
                            permit.command_output(&mut cmd, std::time::Duration::from_secs(12))?;
                        let text = String::from_utf8_lossy(&out.stdout);
                        if !out.status.success() || !valid_version(text.trim()) {
                            return Err(Error::new(
                                "version",
                                "RabbitMQ CLI version probe failed; check the Erlang installation",
                            ));
                        }
                        Ok((rule.clone(), text.trim().to_owned()))
                    },
                )?;
                install.version = version.clone();
                verified.insert(c.bin.clone(), install);
                Ok(version)
            })();
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    version: String::new(),
                    install_dir: c.install_dir,
                    source: c.source.into(),
                    in_path: c.in_path,
                    in_environment: c.in_environment,
                    aliases: c.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}
