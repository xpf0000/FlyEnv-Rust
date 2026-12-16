//! Change a single table in place, preserving unrelated source bytes including comments.
use super::{Lang, MANAGED, PLUGIN, Table, Value};
use flyenv_shared::Result;
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, TableLike};

fn sync(
    table: &mut dyn TableLike,
    keys: &[&str],
    before: Option<&Table>,
    after: &Table,
    lang: Lang,
) -> Result<()> {
    for &key in keys {
        if before.and_then(|t| t.get(key)) == after.get(key) {
            continue;
        }
        let mut value = match after.get(key) {
            None => {
                table.remove(key);
                continue;
            }
            Some(Value::Integer(i)) => (*i).into(),
            Some(Value::String(s)) => s.as_str().into(),
            Some(Value::Array(items)) => {
                let mut array = Array::new();
                for item in items {
                    array.push(item.as_str().ok_or_else(|| lang.error("unsupportedToml"))?);
                }
                toml_edit::Value::Array(array)
            }
            _ => return Err(lang.error("unsupportedToml")),
        };
        if let Some(existing) = table.get_mut(key).and_then(Item::as_value_mut) {
            *value.decor_mut() = existing.decor().clone();
            *existing = value;
        } else {
            table.insert(key, Item::Value(value));
        }
    }
    Ok(())
}

fn render(block: &str, old: Option<&Table>, next: &Table, lang: Lang) -> Result<String> {
    let fail = || lang.error("editTomlInFile");
    let mut doc = if old.is_some() {
        block.parse::<DocumentMut>().map_err(|_| fail())?
    } else {
        let mut doc = DocumentMut::new();
        let mut array = ArrayOfTables::new();
        array.push(toml_edit::Table::new());
        doc["proxies"] = Item::ArrayOfTables(array);
        doc
    };
    let table = doc
        .get_mut("proxies")
        .and_then(Item::as_array_of_tables_mut)
        .and_then(|a| a.get_mut(0))
        .ok_or_else(fail)?;
    sync(table, MANAGED, old, next, lang)?;
    if let Some(plugin) = next.get("plugin").and_then(Value::as_table) {
        if !table.contains_key("plugin") {
            table.insert("plugin", Item::Table(toml_edit::Table::new()));
        }
        let target = table
            .get_mut("plugin")
            .and_then(Item::as_table_like_mut)
            .ok_or_else(fail)?;
        sync(
            target,
            PLUGIN,
            old.and_then(|t| t.get("plugin")).and_then(Value::as_table),
            plugin,
            lang,
        )?;
    } else {
        table.remove("plugin");
    }
    Ok(doc.to_string().trim_end_matches(['\r', '\n']).to_owned())
}

fn header(line: &str) -> bool {
    line.split('#')
        .next()
        .unwrap_or_default()
        .trim()
        .strip_prefix("[[")
        .and_then(|s| s.strip_suffix("]]"))
        .is_some_and(|s| s.trim() == "proxies")
}

fn neighbor(line: &str) -> bool {
    let Some(table) = line.trim_start().strip_prefix('[') else {
        return false;
    };
    !table
        .strip_prefix('[')
        .unwrap_or(table)
        .trim_start()
        .strip_prefix("proxies")
        .is_some_and(|s| s.trim_start().starts_with('.'))
}

pub(super) fn rewrite(
    content: &str,
    index: Option<usize>,
    count: usize,
    old: Option<&Table>,
    next: Option<&Table>,
    lang: Lang,
) -> Result<String> {
    let lines: Vec<_> = content.split_inclusive('\n').collect();
    let headers: Vec<_> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| header(line).then_some(i))
        .collect();
    if headers.len() != count {
        return Err(lang.error("editTomlInFile"));
    }
    let nl = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let Some(index) = index else {
        let block = render(
            "",
            None,
            next.ok_or_else(|| lang.error("invalidProxy"))?,
            lang,
        )?
        .replace('\n', nl);
        return Ok(format!("{content}{nl}{nl}{block}{nl}"));
    };
    let start = *headers
        .get(index)
        .ok_or_else(|| lang.error("editTomlInFile"))?;
    let mut end = start + 1;
    while end < lines.len() && !neighbor(lines[end]) {
        end += 1;
    }
    while end > start + 1
        && (lines[end - 1].trim().is_empty() || lines[end - 1].trim_start().starts_with('#'))
    {
        end -= 1;
    }
    let mut out = lines[..start].concat();
    if let Some(next) = next {
        let block = lines[start..end].concat();
        out.push_str(&render(&block, old, next, lang)?.replace('\n', nl));
        if block.ends_with('\n') {
            out.push_str(nl);
        }
    }
    out.push_str(&lines[end..].concat());
    Ok(out)
}
