use super::*;
use profiles::Profiles;
use proxy::ProxyRow;

macro_rules! request {
    ($name:ident { $($field:ident:$ty:ty),* }) => {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $name { $($field:$ty),* }
    }
}
request!(Empty {});
request!(Raw{zh:bool,name:Option<String>});
request!(Save {
    zh: bool,
    name: String,
    previous: String,
    content: String
});
request!(Transfer { version: String });
request!(Language { zh: bool });
request!(Profile {
    zh: bool,
    name: String
});
request!(Note {
    zh: bool,
    name: String,
    note: String
});
request!(Add {
    zh: bool,
    profile: String,
    proxy: ProxyRow
});
request!(Update {
    zh: bool,
    profile: String,
    name: String,
    proxy: ProxyRow
});
request!(Remove {
    zh: bool,
    profile: String,
    name: String
});

impl<const CLIENT: bool> FrpModule<CLIENT> {
    fn access<T>(&self, zh: bool, run: impl FnOnce(&Profiles<'_>) -> Result<T>) -> Result<T> {
        let _guard = lock(&self.files)?;
        self.check_root()?;
        run(&Profiles::new(&self.owner.path, zh))
    }
    pub(super) fn routes(&self) -> Vec<ModuleOperation<'_>> {
        let mut ops = vec![
            ModuleOperation::new("refreshCatalog", |_: Empty| self.refresh_catalog()),
            ModuleOperation::new("transfers", |_: Empty| self.transfer_progress()),
            ModuleOperation::new("cancelTransfer", |a: Transfer| {
                self.cancel_transfer(&a.version)
            }),
        ];
        if CLIENT {
            ops.extend([
                ModuleOperation::new("getRawConfig", |a: Raw| {
                    self.access(a.zh, |p| p.raw(a.name.as_deref()))
                }),
                ModuleOperation::new("saveRawConfig", |a: Save| {
                    self.access(a.zh, |p| p.save_raw(&a.name, &a.previous, &a.content))
                }),
                ModuleOperation::new("listConfigs", |a: Language| self.access(a.zh, |p| p.list())),
                ModuleOperation::new("createConfig", |a: Note| {
                    self.access(a.zh, |p| p.create(&a.name, &a.note).map(|()| true))
                }),
                ModuleOperation::new("setConfigNote", |a: Note| {
                    self.access(a.zh, |p| p.set_note(&a.name, &a.note).map(|()| true))
                }),
                ModuleOperation::new("setActiveConfig", |a: Profile| {
                    self.access(a.zh, |p| p.activate(&a.name))
                }),
                ModuleOperation::new("deleteConfig", |a: Profile| {
                    self.access(a.zh, |p| p.remove(&a.name))
                }),
                ModuleOperation::new("getProxies", |a: Language| {
                    self.access(a.zh, |p| p.proxies())
                }),
                ModuleOperation::new("addProxy", |a: Add| {
                    self.access(a.zh, |p| p.change_proxy(&a.profile, None, Some(a.proxy)))
                }),
                ModuleOperation::new("updateProxy", |a: Update| {
                    self.access(a.zh, |p| {
                        p.change_proxy(&a.profile, Some(&a.name), Some(a.proxy))
                    })
                }),
                ModuleOperation::new("removeProxy", |a: Remove| {
                    self.access(a.zh, |p| p.change_proxy(&a.profile, Some(&a.name), None))
                }),
            ]);
        } else {
            ops.push(ModuleOperation::new("getDashboard", |_: Empty| {
                let _guard = lock(&self.files)?;
                self.check_root()?;
                server::dashboard(&self.owner.path)
            }));
        }
        ops
    }
}
