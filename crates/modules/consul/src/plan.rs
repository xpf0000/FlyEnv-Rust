use super::*;
use flyenv_core::{
    service_files as files,
    web_panel::{owned_connection, require_ipv4_listener},
};
use std::io::{Read, Write};

pub(super) struct Plan {
    pub bin: PathBuf,
    pub install: discovery::Install,
    pub data: PathBuf,
    pub original: Option<storage::Original>,
    pub settings: settings::Settings,
    pub work: tempfile::TempDir,
}

impl Plan {
    pub fn prepare(
        m: &ConsulModule,
        bin: &Path,
        source: storage::DirectorySource<'_>,
    ) -> Result<Self> {
        let install = m.verified_installation(bin)?;
        let settings = settings::validated(&m.raw(install.major())?.text)?;
        let (data, original) = m.register_directory(bin, install.major(), source)?;
        if original.is_none() {
            m.check_directory(&data, install.major())?;
        }
        m.current_log("consul")?;
        let work = tempfile::Builder::new()
            .prefix("consul-")
            .tempdir_in(m.owner.create_subdirectory(Path::new("runtime"))?)?;
        fs::write(work.path().join("consul.json"), &settings.config)?;
        Ok(Self {
            bin: bin.into(),
            install,
            data,
            original,
            settings,
            work,
        })
    }
    pub fn require_current(&self, m: &ConsulModule) -> Result<()> {
        if m.verified_installation(&self.bin)? != self.install {
            return Err(Error::new("selection", "The Consul installation changed"));
        }
        let config =
            files::checked_private_file(&self.work.path().join("consul.json"), self.work.path())?;
        if fs::read_to_string(config)? != self.settings.config {
            return Err(Error::new(
                "ownership",
                "The Consul launch snapshot changed",
            ));
        }
        Ok(())
    }
    pub fn ready(&self, pid: u32) -> Result<()> {
        let mut socket = owned_connection(pid, self.settings.http)?;
        socket.write_all(
            b"GET /v1/status/leader HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        )?;
        let mut response = String::new();
        socket.take(32768).read_to_string(&mut response)?;
        let leader = format!("127.0.0.1:{}", self.settings.server);
        if !response
            .split_once("\r\n\r\n")
            .is_some_and(|(header, body)| {
                header.split_whitespace().nth(1) == Some("200")
                    && serde_json::from_str::<String>(body).is_ok_and(|s| s == leader)
            })
        {
            return Err(Error::new(
                "ready",
                "Consul is waiting for its local leader",
            ));
        }
        for port in &self.settings.tcp {
            require_ipv4_listener(pid, *port)?;
        }
        Ok(())
    }
}
