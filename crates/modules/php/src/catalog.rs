use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec, OfficialBrew, PortQuery};
use std::path::Path;

pub(super) fn spec() -> CatalogSpec {
    CatalogSpec {
        package: "php",
        brew_lookup: BrewLookup::CoreAndTap,
        official_brew: Some(OfficialBrew {
            tap: "shivammathur/php",
            families: &["php"],
        }),
        row_actions: true,
        port_description: "PHP: Hypertext Preprocessor",
        port_package: Some(PortQuery {
            category: "lang www",
            installed: Some(|name| Path::new("/opt/local/bin").join(name).exists()),
            install_option: Some(|name| {
                matches!(name, "php52" | "php53" | "php54" | "php55" | "php56")
                    .then_some("configure.compiler=macports-clang-10")
            }),
            .."php".into()
        }),
        port_version: None,
        port_companions: Some(|name| {
            ["fpm", "mysql", "apache2handler", "iconv"]
                .map(|suffix| format!("{name}-{suffix}"))
                .into()
        }),
    }
}
