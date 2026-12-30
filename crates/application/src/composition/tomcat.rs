use super::*;
use flyenv_tomcat::site::{Action, Catalog, Change, Registry, Site};
use serde_json::Value;

pub(super) struct TomcatSites {
    pub root: PathBuf,
    pub sites: Arc<Mutex<Option<Arc<Sites>>>>,
    pub license: Arc<crate::licensing::Authority>,
    #[cfg(windows)]
    pub trust: Arc<flyenv_hosts::WindowsSiteTrust>,
}

fn decode(rows: Vec<Value>) -> Result<Vec<Site>> {
    rows.into_iter()
        .map(|row| serde_json::from_value(row).map_err(|error| Error::new("tomcatSite", error)))
        .collect()
}

impl Registry for TomcatSites {
    fn position(&self, args: flyenv_tomcat::site::Position) -> Result<Catalog> {
        open_sites(&self.sites, &self.root)?.position_tomcat(
            &args.revision,
            args.id,
            args.is_top,
            args.index,
        )?;
        self.read()
    }
    fn deploy(
        &self,
        check: &mut dyn FnMut(&[Site], bool) -> Result<()>,
    ) -> Result<Option<(String, u64)>> {
        let path = flyenv_hosts::registry_path(&self.root)?;
        if !path.is_symlink() && !path.try_exists()? {
            check(&[], false)?;
            return Ok(None);
        }
        open_sites(&self.sites, &self.root)?.deploy_tomcat(|rows| check(&decode(rows)?, true))
    }

    fn trust_issued(&self, revision: &str, id: u64) -> Result<Option<String>> {
        let sites = open_sites(&self.sites, &self.root)?;
        #[cfg(windows)]
        return self.trust.prepare_tomcat(&sites, revision, id).map(Some);
        #[cfg(unix)]
        sites.trust_tomcat(revision, id).map(|_| None)
    }
    fn release(&self, revision: &str, site: &Site) -> Result<()> {
        open_sites(&self.sites, &self.root)?.release_tomcat_leaf(
            revision,
            site.id,
            &site.name,
            &site.ssl.cert,
            &site.ssl.key,
        )
    }
    fn read(&self) -> Result<Catalog> {
        let path = flyenv_hosts::registry_path(&self.root)?;
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(Catalog {
                revision: "missing".into(),
                items: Vec::new(),
                other_names: Vec::new(),
                has_sites: false,
                warning: None,
                restart: None,
                certificate_error: None,
                certificate_needs_helper: None,
                certificate_request: None,
            });
        }
        let (revision, listing) = open_sites(&self.sites, &self.root)?.tomcat_rows()?;
        Ok(Catalog {
            revision,
            items: decode(listing.rows)?,
            other_names: listing.other_names,
            has_sites: listing.has_sites,
            warning: None,
            restart: None,
            certificate_error: None,
            certificate_needs_helper: None,
            certificate_request: None,
        })
    }

    fn save(
        &self,
        change: Change,
        check: &mut dyn FnMut(&[Site]) -> Result<()>,
    ) -> Result<(Catalog, bool, Option<u64>)> {
        let mut items = Vec::new();
        let mut other_names = Vec::new();
        let mut has_sites = false;
        let action = match change.action {
            Action::Add => "add",
            Action::Edit => "edit",
            Action::Del => "del",
        };
        let row = serde_json::to_value(&change.site).map_err(|error| Error::new("site", error))?;
        let (revision, warning, issued, repaired) = open_sites(&self.sites, &self.root)?
            .save_tomcat(
                &change.revision,
                action,
                row,
                || self.license.active(),
                |others| change.validate_edited_site(others),
                |listing| {
                    other_names = listing.other_names;
                    has_sites = listing.has_sites;
                    items = decode(listing.rows)?;
                    check(&items)
                },
            )?;
        Ok((
            Catalog {
                revision,
                items,
                other_names,
                has_sites,
                warning,
                restart: None,
                certificate_error: None,
                certificate_needs_helper: None,
                certificate_request: None,
            },
            issued,
            repaired,
        ))
    }
}
