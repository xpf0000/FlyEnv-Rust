use super::*;
use flyenv_tomcat::site::{Action, Catalog, Change, Registry, Site};
use serde_json::Value;

pub(super) struct TomcatSites {
    pub root: PathBuf,
    pub sites: Arc<Mutex<Option<Arc<Sites>>>>,
    pub license: Arc<crate::licensing::Authority>,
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
        let path = self.root.join("hosts/host.json");
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(Catalog {
                revision: "missing".into(),
                items: Vec::new(),
                other_names: Vec::new(),
                warning: None,
                restart: None,
            });
        }
        let (revision, rows, other_names) = open_sites(&self.sites, &self.root)?.tomcat_rows()?;
        Ok(Catalog {
            revision,
            items: decode(rows)?,
            other_names,
            warning: None,
            restart: None,
        })
    }

    fn save(
        &self,
        change: Change,
        check: &mut dyn FnMut(&[Site]) -> Result<()>,
    ) -> Result<Catalog> {
        let mut items = Vec::new();
        let mut other_names = Vec::new();
        let action = match change.action {
            Action::Add => "add",
            Action::Edit => "edit",
            Action::Del => "del",
        };
        let row = serde_json::to_value(change.site).map_err(|error| Error::new("site", error))?;
        let (revision, warning) = open_sites(&self.sites, &self.root)?.save_tomcat(
            &change.revision,
            action,
            row,
            || self.license.active(),
            |rows, names| {
                other_names = names;
                items = decode(rows)?;
                check(&items)
            },
        )?;
        Ok(Catalog {
            revision,
            items,
            other_names,
            warning,
            restart: None,
        })
    }
}
