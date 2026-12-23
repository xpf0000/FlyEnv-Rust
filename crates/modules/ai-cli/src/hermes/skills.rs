use super::*;
use crate::skills::{Entry, Save, disk};
use std::collections::{HashMap, HashSet};
pub(super) mod disabled;

#[derive(Default)]
struct Source {
    generation: u64,
    names: HashSet<String>,
}
impl Source {
    fn begin(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }
    fn apply(&mut self, id: u64, page: &Page) -> Result<()> {
        if self.generation != id {
            return Err(Error::new("superseded", "Newer Hermes search"));
        }
        self.names = page.list.iter().map(|r| r.name.clone()).collect();
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Catalog {
    installed: Mutex<Vec<Installed>>,
    online: Mutex<HashMap<String, Source>>,
    edit: Mutex<()>,
}
fn valid_key(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name.len() <= 512
        && !name.chars().any(char::is_control)
}
fn component(name: &str) -> bool {
    valid_key(name) && !matches!(name, "." | "..") && !name.contains('/')
}
impl Catalog {
    pub(super) fn check_online(&self, name: &str) -> Result<()> {
        if valid_key(name)
            && lock(&self.online)?
                .values()
                .any(|row| row.names.contains(name))
        {
            Ok(())
        } else {
            Err(invalid())
        }
    }
    fn find(&self, req: &Selection) -> Result<Installed> {
        lock(&self.installed)?
            .iter()
            .find(|r| r.name == req.name && r.category == req.category)
            .cloned()
            .ok_or_else(invalid)
    }
}
#[derive(Serialize, Clone)]
struct Installed {
    name: String,
    category: String,
    source: String,
    trust: String,
    enabled: Option<bool>,
}
#[derive(Serialize)]
struct Row {
    num: u32,
    name: String,
    description: String,
    source: String,
    trust: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    list: Vec<Row>,
    current_page: u32,
    total_pages: u32,
    total: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    source: String,
    query: String,
    page: u32,
    size: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    name: String,
    category: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    action: String,
    selection: Selection,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inspect {
    name: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Write {
    selection: Selection,
    text: String,
    revision: String,
}

fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .map(str::trim)
        .filter(|s| s.starts_with('│') && !s.trim_start_matches('│').trim_start().starts_with('─'))
        .map(|s| s.split('│').map(str::trim).collect())
}
fn installed(text: &str, disabled: Option<&[String]>) -> Vec<Installed> {
    rows(text)
        .filter(|r| r.len() >= 5 && r[1] != "Name" && component(r[1]) && component(r[2]))
        .map(|r| Installed {
            name: r[1].into(),
            category: r[2].into(),
            source: r[3].into(),
            trust: r[4].into(),
            enabled: disabled.map(|items| !items.iter().any(|name| name == r[1])),
        })
        .collect()
}
fn parse_page(text: &str, page: u32, search: bool) -> Page {
    let mut list: Vec<Row> = vec![];
    for c in rows(text).filter(|c| c.len() >= 6) {
        if search {
            if c[1].is_empty()
                && !c[2].is_empty()
                && let Some(row) = list.last_mut()
            {
                row.description.push(' ');
                row.description.push_str(c[2]);
            }
            if !valid_key(c[1]) || c[1] == "Name" {
                continue;
            }
            list.push(Row {
                num: list.len() as u32 + 1,
                name: c[1].into(),
                description: c[2].into(),
                source: c[3].into(),
                trust: c[4].into(),
            });
        } else if let Ok(num) = c[1].parse::<u32>() {
            if valid_key(c[2]) {
                list.push(Row {
                    num,
                    name: c[2].into(),
                    description: c[3].into(),
                    source: c[4].into(),
                    trust: c[5].into(),
                });
            }
        } else if let Some(last) = list.last_mut()
            && !c[3].is_empty()
        {
            last.description.push(' ');
            last.description.push_str(c[3]);
        }
    }
    let mut result = Page {
        total: list.len() as u32,
        list,
        current_page: if search { 1 } else { page },
        total_pages: 1,
    };
    if !search {
        if let Some(cap) = regex::Regex::new(r"page\s*(\d+)/(\d+)")
            .ok()
            .and_then(|re| re.captures(text))
        {
            result.current_page = cap[1].parse().unwrap_or(page);
            result.total_pages = cap[2].parse().unwrap_or(1);
        }
        if let Some(cap) = regex::Regex::new(r"(\d+)\s+skills?\s+loaded")
            .ok()
            .and_then(|re| re.captures(text))
        {
            result.total = cap[1].parse().unwrap_or(result.total);
        }
    }
    result
}

impl Hermes {
    fn browse(&self, req: Query) -> Result<Page> {
        if !matches!(
            req.source.as_str(),
            "all" | "official" | "skills-sh" | "well-known" | "github" | "clawhub" | "lobehub"
        ) || !matches!(req.size, 10 | 20 | 50)
            || req.page == 0
            || req.query.len() > 1024
            || req.query.chars().any(char::is_control)
            || req.query.starts_with('-')
        {
            return Err(invalid());
        }
        let id = lock(&self.skills.online)?
            .entry(req.source.clone())
            .or_default()
            .begin();
        let size = req.size.to_string();
        let search = !req.query.is_empty();
        let text = if search {
            self.run(&["skills", "search", &req.query, "--limit", &size])?
        } else {
            self.run(&[
                "skills",
                "browse",
                "--page",
                &req.page.to_string(),
                "--size",
                &size,
                "--source",
                &req.source,
            ])?
        };
        let result = parse_page(&text, req.page, search);
        lock(&self.skills.online)?
            .entry(req.source)
            .or_default()
            .apply(id, &result)?;
        Ok(result)
    }

    fn entry(&self, selection: &Selection) -> Result<Entry> {
        let info = self.skills.find(selection)?;
        let file = self
            .paths()?
            .config
            .join("skills")
            .join(info.category)
            .join(&info.name)
            .join("SKILL.md");
        if file.parent().ok_or_else(invalid)?.canonicalize()?
            != file.parent().ok_or_else(invalid)?
        {
            return Err(invalid());
        }
        // Hermes exposes SKILL.md editing even for bundled skills.
        Ok(Entry {
            name: info.name,
            description: String::new(),
            path: Some(file),
            builtin: false,
        })
    }

    fn action(&self, req: Action) -> Result<bool> {
        let _edit = self
            .skills
            .edit
            .try_lock()
            .map_err(|_| Error::new("busy", "A Hermes skill action is in progress"))?;
        let row = self.skills.find(&req.selection)?;
        let paths = self.paths()?;
        let name = row.name.as_str();
        if matches!(req.action.as_str(), "update" | "uninstall" | "reset")
            && lock(&self.skills.installed)?
                .iter()
                .filter(|item| item.name == name)
                .count()
                != 1
        {
            return Err(invalid());
        }
        match req.action.as_str() {
            "enable" | "disable" => return disabled::change(&paths, name, req.action == "disable"),
            "file" | "category" => {
                let dir = paths.config.join("skills").join(row.category);
                if req.action == "file" {
                    return disk::finder(&paths, &dir.join(name).join("SKILL.md"), true);
                }
                return disk::finder(&paths, &dir, false);
            }
            "update" if row.source != "builtin" => self.run(&["skills", "update", name])?,
            "uninstall" if req.confirmed && row.source != "builtin" => {
                self.run(&["skills", "uninstall", name])?
            }
            "reset" if req.confirmed => {
                self.run(&["skills", "reset", name, "--yes", "--restore"])?
            }
            _ => return Err(invalid()),
        };
        Ok(true)
    }
    pub(super) fn skill_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("installedSkills", |_: Empty| {
                let _edit = lock(&self.skills.edit)?;
                let list = installed(
                    &self.run(&["skills", "list", "--source", "all"])?,
                    disabled::read(&self.paths()?).ok().as_deref(),
                );
                lock(&self.skills.installed)?.clone_from(&list);
                Ok(list)
            }),
            ModuleOperation::new("browseSkills", |req: Query| self.browse(req)),
            ModuleOperation::new("inspectSkill", |req: Inspect| {
                self.skills.check_online(&req.name)?;
                self.run(&["skills", "inspect", &req.name])
            }),
            ModuleOperation::new("skillAction", |req: Action| self.action(req)),
            ModuleOperation::new("openSkillsDir", |_: Empty| {
                let paths = self.paths()?;
                disk::prepare(&paths)?;
                disk::finder(&paths, &paths.config.join("skills"), false)
            }),
            ModuleOperation::new("readSkill", |req: Selection| disk::read(&self.entry(&req)?)),
            ModuleOperation::new("saveSkill", |req: Write| {
                let _edit = lock(&self.skills.edit)?;
                disk::save(
                    &self.entry(&req.selection)?,
                    &Save {
                        id: String::new(),
                        revision: req.revision,
                        text: req.text,
                    },
                )
            }),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_continuations_and_stale_responses() -> Result<()> {
        let text = "│ Name │ Description │ Source │ Trust │ ID │\n│ ─── │ ─── │ ─── │ ─── │ ─── │\n│ demo │ part one │ github │ local │ sample/name │\n│   │ continued │ │ │ │";
        let result = parse_page(text, 1, true);
        assert_eq!(result.list.len(), 1);
        assert_eq!(result.list[0].description, "part one continued");
        let mut source = Source::default();
        let old = source.begin();
        let new = source.begin();
        source.apply(new, &result)?;
        assert_eq!(
            source
                .apply(old, &parse_page("", 1, false))
                .unwrap_err()
                .code,
            "superseded"
        );
        assert!(source.names.contains("demo"));
        Ok(())
    }
    #[test]
    fn browse_and_install_list_have_distinct_columns() {
        let result = parse_page(
            "page 2/4 71 skills loaded\n│ 21 │ x │ Wrap │ hub │ safe │\n│ │ │ next │ │ │",
            1,
            false,
        );
        assert_eq!(
            (result.current_page, result.total_pages, result.total),
            (2, 4, 71)
        );
        assert_eq!(result.list[0].description, "Wrap next");
        let list = installed("│ ─── │ ─── │ ─── │ ─── │\n│ x │ cat │ hub │ safe │", None);
        assert_eq!(list.len(), 1);
        assert!(list[0].enabled.is_none());
    }
}
