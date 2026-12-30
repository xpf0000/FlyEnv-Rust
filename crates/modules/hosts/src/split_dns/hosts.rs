//! Hosts-only settings use the platform writer. No split DNS enrollment or
//! resolver changes run on Linux or Windows. Authorization is part of the
//! write, never of reading the switches.
use super::*;

impl State {
    pub(super) fn hosts_options(&self, sites: &Sites) -> Result<Options> {
        if let Some((options, _)) = self.unsaved {
            return Ok(options);
        }
        let (write_hosts, ipv6) = hosts_preferences(sites.application_root())?;
        Ok(Options {
            enabled: false,
            write_hosts,
            ipv6,
        })
    }

    pub(super) fn hosts_status(&self, sites: &Sites) -> Result<Status> {
        let options = self.hosts_options(sites)?;
        let rows = sites.registration_rows()?;
        let stamp = serde_json::to_vec(&(options, &rows)).map_err(failure)?;
        Ok(Status {
            options,
            available: false,
            helper: HelperState::Unavailable,
            running: false,
            port: 1053,
            domains: BTreeSet::new(),
            installed: BTreeSet::new(),
            conflicts: BTreeSet::new(),
            error: self.preferences_warning(),
            preferences_error: self.unsaved.as_ref().map(|(_, detail)| detail.clone()),
            revision: format!("{:x}", Sha256::digest(stamp)),
        })
    }
}

impl Controller {
    #[cfg(any(target_os = "linux", windows))]
    pub(crate) fn sync_hosts(&self, sites: &Sites, writer: &crate::writer::Writer) -> Result<bool> {
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        let options = state.hosts_options(sites)?;
        self.write_hosts(sites, &mut state, options, writer)
    }

    #[cfg(any(target_os = "linux", windows))]
    fn write_hosts(
        &self,
        sites: &Sites,
        _state: &mut State,
        options: Options,
        _writer: &crate::writer::Writer,
    ) -> Result<bool> {
        #[cfg(target_os = "linux")]
        return self.sync_linux(sites, _state, options, false);
        #[cfg(windows)]
        _writer.sync_with(sites, options.write_hosts, options.ipv6)
    }

    #[cfg(any(target_os = "linux", windows))]
    pub(crate) fn configure_hosts(
        &self,
        sites: &Sites,
        args: Request,
        writer: &crate::writer::Writer,
    ) -> Result<Status> {
        self.change_hosts(sites, args, |state, options| {
            self.write_hosts(sites, state, options, writer).map(drop)
        })
    }

    fn change_hosts(
        &self,
        sites: &Sites,
        args: Request,
        write: impl FnOnce(&mut State, Options) -> Result<()>,
    ) -> Result<Status> {
        let mut state = lock(&self.0)?;
        let before = state.hosts_status(sites)?;
        if state.closed || args.enabled || before.revision != args.revision {
            return Err(failure("Site DNS changed. Refresh and retry."));
        }
        let options = Options {
            enabled: false,
            write_hosts: args.write_hosts,
            ipv6: args.ipv6,
        };
        write(&mut state, options)?;
        // Once the hosts write succeeded the effective switches must survive
        // a preference error in this session. Never replay the system write.
        state.persist(sites.application_root(), options);
        state.hosts_status(sites)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_hosts_have_a_distinct_preferences_warning_without_another_write() {
        let root = tempfile::tempdir().unwrap();
        let sites = Sites::open(root.path()).unwrap();
        let controller = &sites.dns;
        let initial = lock(&controller.0).unwrap().hosts_status(&sites).unwrap();
        let initial_json = serde_json::to_value(&initial).unwrap();
        assert!(initial_json.get("preferencesError").is_none());
        let request = Request {
            enabled: false,
            write_hosts: false,
            ipv6: true,
            revision: initial.revision,
        };
        let mut writes = 0;
        let updated = controller
            .change_hosts(&sites, request, |_, options| {
                assert!(!options.write_hosts);
                writes += 1;
                // Simulate a failed preferences commit after the hosts write.
                std::fs::create_dir(root.path().join(FILE)).unwrap();
                Ok(())
            })
            .unwrap();
        let encoded = serde_json::to_value(&updated).unwrap();
        let detail = encoded["preferencesError"].as_str().unwrap();
        assert!(!detail.is_empty());
        assert_eq!(
            encoded["error"],
            format!("Network change applied, preferences not saved: {detail}")
        );
        let later = lock(&controller.0).unwrap().hosts_status(&sites).unwrap();
        assert_eq!(later.revision, updated.revision);
        assert!(!later.options.write_hosts);
        assert_eq!(writes, 1);
    }

    #[test]
    fn hosts_switches_commit_only_after_write_and_reject_stale_or_split_dns_requests() {
        let root = tempfile::tempdir().unwrap();
        let sites = Sites::open(root.path()).unwrap();
        let controller = &sites.dns;
        let initial = lock(&controller.0).unwrap().hosts_status(&sites).unwrap();
        assert!(initial.options.write_hosts && initial.options.ipv6);
        let request = |enabled| Request {
            enabled,
            write_hosts: true,
            ipv6: false,
            revision: initial.revision.clone(),
        };
        assert!(
            controller
                .change_hosts(&sites, request(true), |_, _| panic!("no split DNS"))
                .is_err()
        );
        assert!(
            controller
                .change_hosts(&sites, request(false), |_, _| Err(failure("cancelled")))
                .is_err()
        );
        assert!(!root.path().join(FILE).exists());
        let updated = controller
            .change_hosts(&sites, request(false), |_, options| {
                assert!(options.write_hosts && !options.ipv6);
                assert!(!root.path().join(FILE).exists());
                Ok(())
            })
            .unwrap();
        assert_ne!(initial.revision, updated.revision);
        assert_eq!(
            hosts_preferences(sites.application_root()).unwrap(),
            (true, false)
        );
        assert!(
            controller
                .change_hosts(&sites, request(false), |_, _| panic!("no stale writes"))
                .is_err()
        );
    }
}
