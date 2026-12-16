use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    running: bool,
}

#[derive(Serialize, Default)]
pub(super) struct Gateway {
    pub(super) installed: bool,
    pub(super) running: bool,
}

pub(super) fn parse(text: &str) -> Gateway {
    let running = [
        "User gateway service is running",
        "Gateway service is loaded",
        "Active: active (running)",
    ]
    .iter()
    .any(|s| text.contains(s))
        && regex::Regex::new(r#"(PID:\s+[0-9]+(?:\s|$)|"PID" = [0-9]+;)"#)
            .unwrap()
            .is_match(text);
    let installed = running
        || [
            "Gateway service is not loaded",
            "Service definition matches",
            "User gateway service is stopped",
            "Loaded: loaded",
        ]
        .iter()
        .any(|s| text.contains(s));
    Gateway { installed, running }
}
impl Hermes {
    pub(super) fn status(&self) -> Result<Gateway> {
        let paths = self.profile(false)?;
        let command = discovery::named_command("hermes", &paths)?;
        if (command.is_absolute() && !command.try_exists()?)
            || (!command.is_absolute()
                && !paths
                    .search
                    .iter()
                    .any(|dir| discovery::executable(&dir.join("hermes"))))
        {
            return Ok(Gateway::default());
        }
        self.query_gateway()
    }
    fn query_gateway(&self) -> Result<Gateway> {
        self.run(&["gateway", "status"]).map(|text| parse(&text))
    }
    pub(super) fn gateway(&self, req: Change) -> Result<Gateway> {
        let _guard = self
            .gateway
            .try_lock()
            .map_err(|_| Error::new("busy", "Hermes gateway operation pending"))?;
        if !req.running {
            let stopped = self.run(&["gateway", "stop"]);
            let checked = self.query_gateway();
            stopped?;
            let state = checked?;
            if state.running {
                return Err(Error::new("stopping", "Hermes gateway is still running"));
            }
            return Ok(state);
        }
        let started = self.run(&["gateway", "start"]);
        for attempt in 0..2 {
            for _ in 0..30 {
                check_active()?;
                std::thread::sleep(Duration::from_millis(100));
            }
            match self.query_gateway() {
                Ok(state) if state.running => return Ok(state),
                Err(error) if attempt == 1 => return Err(error),
                _ => {}
            }
        }
        started?;
        Err(Error::new("start", "Hermes gateway did not start"))
    }
}
