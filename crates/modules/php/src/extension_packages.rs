//! PHP extension packages for one verified major.minor and its extension directory.
use flyenv_module_api::package_catalog::PackageSource;
use std::collections::BTreeSet;

#[derive(serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExtensionPackage {
    pub name: String,
    pub lib_name: String,
    pub soname: String,
    pub zend: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
}

fn library(source: PackageSource, name: &str) -> String {
    let stem = match name {
        "pecl_http" => "http",
        "phpredis" if source == PackageSource::Brew => "redis",
        "phalcon3" | "phalcon4" | "phalcon5" => "phalcon",
        "tideways_xhprof" if source == PackageSource::Port => "xhprof",
        "postgresql" if source == PackageSource::Port => "pgsql",
        "mysql" if source == PackageSource::Port => "mysqli",
        _ => name,
    };
    format!("{stem}.so")
}

pub(super) fn parse(source: PackageSource, version: &str, stdout: &str) -> Vec<ExtensionPackage> {
    let (prefix, suffix) = match source {
        PackageSource::Brew => ("shivammathur/extensions/".to_owned(), format!("@{version}")),
        PackageSource::Port => (format!("php{}-", version.replace('.', "")), String::new()),
    };
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for line in stdout.lines() {
        let lib_name = match source {
            PackageSource::Brew => line.trim(),
            PackageSource::Port if line.contains("lang www") => continue,
            PackageSource::Port => line.split('\t').next().unwrap_or_default().trim(),
        };
        let Some(stem) = lib_name
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(&suffix))
        else {
            continue;
        };
        // Search is broader than the set of valid formula/port identifiers.
        if !stem.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !stem
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"+_.-".contains(&c))
            || !seen.insert(lib_name)
        {
            continue;
        }
        let name = match source {
            PackageSource::Brew => stem.to_owned(),
            PackageSource::Port => stem.to_ascii_lowercase(),
        };
        let soname = library(source, &name);
        rows.push(ExtensionPackage {
            dependencies: Vec::new(),
            zend: name == "xdebug",
            lib_name: lib_name.to_owned(),
            name,
            soname,
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use PackageSource::{Brew, Port};

    #[test]
    fn homebrew_phpredis_uses_the_redis_module_without_renaming_the_formula() {
        let formula = "shivammathur/extensions/phpredis@8.7";
        let rows = parse(Brew, "8.7", formula);
        assert_eq!(rows[0].lib_name, formula);
        assert_eq!(rows[0].name, "phpredis");
        assert_eq!(rows[0].soname, "redis.so");
        assert!(!rows[0].zend);
        assert_eq!(library(Port, "phpredis"), "phpredis.so");
    }

    #[test]
    fn brew_keeps_formula_identity_and_original_order_for_live_directory_changes() {
        let stdout = "shivammathur/extensions/yaml@8.4\r\n\
                      shivammathur/extensions/xdebug@8.4\n\
                      shivammathur/extensions/phalcon5@8.4\n\
                      shivammathur/extensions/pecl_http@8.4\n\
                      shivammathur/extensions/phalcon3@8.4\n\
                      shivammathur/extensions/phalcon4@8.4\n\
                      shivammathur/extensions/xdebug@8.4";
        let rows = parse(Brew, "8.4", stdout);
        assert_eq!(
            rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
            [
                "yaml",
                "xdebug",
                "phalcon5",
                "pecl_http",
                "phalcon3",
                "phalcon4"
            ]
        );
        assert_eq!(rows[1].lib_name, "shivammathur/extensions/xdebug@8.4");
        assert!(rows[1].zend);
        assert!(!rows[3].zend);
        assert_eq!(rows[3].soname, "http.so");
        assert!(
            rows.iter()
                .filter(|r| r.name.starts_with("phalcon"))
                .all(|r| r.soname == "phalcon.so")
        );
    }

    #[test]
    fn ports_exclude_sapis_and_lowercase_only_the_display_and_library_names() {
        let stdout = "php84-fpm\t8.4\tlang www\tFastCGI\n\
                      php84-MySQL\t8.4\tphp\tMySQL driver\n\
                      php84-postgresql\t8.4\tphp\n\
                      php84-tideways_xhprof\t8.4\tphp\n\
                      php84-Xdebug\t3.4\tphp";
        let rows = parse(Port, "8.4", stdout);
        assert_eq!(
            rows.iter().map(|r| r.soname.as_str()).collect::<Vec<_>>(),
            ["mysqli.so", "pgsql.so", "xhprof.so", "xdebug.so"]
        );
        assert_eq!(rows[0].lib_name, "php84-MySQL");
        assert_eq!(rows[0].name, "mysql");
        assert!(rows[3].zend);
        assert_eq!(library(Brew, "mysql"), "mysql.so");
    }

    #[test]
    fn unrelated_and_malformed_search_results_cannot_become_package_arguments() {
        let stdout = "other/tap/foo@8.4\n\
                      shivammathur/extensions/foo@8.40\n\
                      shivammathur/extensions/foo@8.3@8.4\n\
                      shivammathur/extensions/../foo@8.4\n\
                      shivammathur/extensions/foo --verbose@8.4\n\
                      shivammathur/extensions/@8.4\n\
                      php83-xdebug\nphp84-../../foo\nphp84--all\nphp84-bad;arg\nphp84-";
        for source in [Brew, Port] {
            assert!(parse(source, "8.4", stdout).is_empty());
        }
    }
}
