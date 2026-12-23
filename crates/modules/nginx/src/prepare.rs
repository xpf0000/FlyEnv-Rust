//! Inspect simple, line-oriented legacy configurations without regenerating
//! the file. Ambiguous syntax stays with nginx's own parser.
use super::*;
use flyenv_core::files;

const TEMPS: [&str; 5] = ["client_body", "proxy", "fastcgi", "uwsgi", "scgi"];

struct Http<'a> {
    offset: usize,
    names: BTreeSet<&'a str>,
    sites: bool,
    other_include: bool,
}

fn inspect(text: &str) -> Option<Http<'_>> {
    let mut depth = 0usize;
    let mut offset = 0;
    let mut inside = false;
    let mut http = None;
    for raw in text.split_inclusive('\n') {
        offset += raw.len();
        let line = raw.split('#').next()?.trim();
        if line.is_empty() {
            continue;
        }
        if line == "}" {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                inside = false;
            }
            continue;
        }
        let body = line.strip_suffix(['{', ';'])?.trim();
        if body.contains(['{', '}', ';', '\\', '"', '\'']) {
            return None;
        }
        if line.ends_with('{') {
            if depth == 0 && body == "http" {
                if http.is_some() {
                    return None;
                }
                inside = true;
                http = Some(Http {
                    offset,
                    names: BTreeSet::new(),
                    sites: false,
                    other_include: false,
                });
            }
            depth += 1;
        } else if inside && depth == 1 {
            let block = http.as_mut()?;
            let name = body.split_whitespace().next()?;
            block.names.insert(name);
            if name == "include" {
                match body.strip_prefix(name)?.trim() {
                    "flyenv-sites.conf" => block.sites = true,
                    "mime.types" => (),
                    _ => block.other_include = true,
                }
            }
        }
    }
    if depth == 0 { http } else { None }
}

fn repaired(text: &str) -> Option<String> {
    let http = inspect(text)?;
    if http.other_include {
        return None;
    }
    let newline = if text[..http.offset].ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut missing = String::new();
    for name in TEMPS {
        let key = format!("{name}_temp_path");
        if !http.names.contains(key.as_str()) {
            missing.push_str(&format!("    {key} run/{name}_temp;{newline}"));
        }
    }
    if missing.is_empty() {
        return None;
    }
    let mut result = text.to_owned();
    result.insert_str(http.offset, &missing);
    Some(result)
}

impl NginxModule {
    pub(super) fn prepare_temp_paths(&self) -> Result<()> {
        let _write = lock(&self.file_write)?;
        let config = self.read_config()?;
        if let Some(text) = repaired(&config.text) {
            files::save_private_config(&self.config(), &self.root, &text, &config.revision)?;
        }
        Ok(())
    }

    pub(super) fn restore_template(&self, text: String) -> Result<String> {
        if text == FACTORY && inspect(&self.read_config()?.text).is_some_and(|http| http.sites) {
            return Ok(sites::with_site_include(&text));
        }
        Ok(text)
    }
}

#[test]
fn legacy_paths_preserve_user_values_and_skip_ambiguous_configs() {
    let original = "# http {\r\nhttp { # old\r\n  proxy_temp_path custom;\r\n  server {\r\n    fastcgi_temp_path local;\r\n  }\r\n}\r\n";
    let result = repaired(original).expect("missing paths");
    assert!(result.ends_with(&original[original.find("  proxy").unwrap()..]));
    assert_eq!(result.matches("_temp_path run/").count(), 4);
    assert_eq!(result.matches('\n').count(), result.matches("\r\n").count());
    assert_eq!(repaired(&result), None);
    for complex in [
        "http {\n",
        "http {\n}\nhttp {\n}\n",
        "http {\n include custom.conf;\n}",
        "http { proxy_temp_path p; }",
    ] {
        assert_eq!(repaired(complex), None);
    }
}
