//! Shared by the managed process and the one-shot macOS Terminal dispatch.
//! Values are data, never evaluated as shell code.
use super::super::{EnvironmentType, LanguageProject};
use flyenv_shared::{Error, Result};
use std::{borrow::Cow, collections::BTreeMap};

fn js_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

pub(super) fn read(project: &LanguageProject) -> Result<BTreeMap<String, String>> {
    let text = match project.env_var_type {
        EnvironmentType::None => return Ok(BTreeMap::new()),
        EnvironmentType::Specify => Cow::Borrowed(project.env_var.as_str()),
        // FlyEnv treats an unreadable optional file as absent on every launch.
        // Do not substitute the contents of the inactive text field.
        EnvironmentType::File if project.env_file.is_empty() => return Ok(BTreeMap::new()),
        EnvironmentType::File => Cow::Owned(
            crate::files::import_config(&project.path.join(&project.env_file)).unwrap_or_default(),
        ),
    };
    let mut variables = BTreeMap::new();
    // Project.ts delegates to LanguageProject.startService. Its regexes operate
    // on LF-separated lines, including any trailing CR in the value.
    for line in text.split('\n') {
        let line = match line.trim_start_matches(js_space).split_once(js_space) {
            Some((word, rest)) if word.eq_ignore_ascii_case("export") => {
                rest.trim_start_matches(js_space)
            }
            _ => line,
        };
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.is_empty()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || value.is_empty()
            || value.contains(['\r', '\u{2028}', '\u{2029}'])
        {
            continue;
        }
        if value.contains('\0') {
            return Err(Error::new("argument", "Invalid project environment value"));
        }
        let value = value.strip_prefix(['"', '\'']).unwrap_or(value);
        let value = value.strip_suffix(['"', '\'']).unwrap_or(value);
        variables.insert(name.to_owned(), value.to_owned());
    }
    Ok(variables)
}

#[cfg(unix)]
pub(super) fn for_runtime(
    project: &LanguageProject,
    runtime: &dyn super::ProjectRuntime,
    bin: Option<&std::path::Path>,
) -> Result<BTreeMap<String, String>> {
    let mut variables = read(project)?;
    if let Some(bin) = bin {
        runtime.project_defaults(bin, &mut variables)?;
    }
    Ok(variables)
}
