//! Directory indexes for the selected HTTP root.

use super::http::uri_path;
use cap_std::fs::Dir;
use serde::Serialize;
use std::{fmt::Write, io, path::Path};

#[derive(Serialize)]
struct Listing {
    files: Vec<FileRow>,
    directory: String,
    paths: Vec<Crumb>,
}

#[derive(Serialize)]
struct Crumb {
    name: String,
    url: String,
}

#[derive(Serialize)]
struct FileRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dir: Option<String>,
    base: String,
    ext: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    relative: String,
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<String>,
    title: String,
}

pub(super) fn listing(name: &str, dir: &Dir, parts: &[&str], json: bool) -> io::Result<String> {
    let current = if parts.is_empty() {
        "/".to_owned()
    } else {
        format!("/{}", parts.join("/"))
    };
    let breadcrumb = breadcrumbs(name, parts);
    let directory = breadcrumb.iter().map(|part| part.name.as_str()).collect();
    let mut files = Vec::new();
    for entry in dir.entries()? {
        match row(entry?, &current) {
            Ok(Some(row)) => files.push(row),
            Ok(None) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    files.sort_unstable_by(|a, b| a.base.cmp(&b.base));
    if let Some((_, parent)) = parts.split_last() {
        let relative = if parent.is_empty() {
            "/".to_owned()
        } else {
            format!("/{}/", parent.join("/"))
        };
        files.insert(
            0,
            FileRow {
                root: None,
                dir: None,
                base: "..".into(),
                ext: String::new(),
                name: None,
                title: relative.clone(),
                relative,
                kind: "directory",
                size: None,
            },
        );
    }
    let listing = Listing {
        files,
        directory,
        paths: breadcrumb,
    };
    if json {
        serde_json::to_string(&listing).map_err(io::Error::other)
    } else {
        Ok(html(&listing))
    }
}

fn breadcrumbs(name: &str, parts: &[&str]) -> Vec<Crumb> {
    let mut breadcrumbs = vec![Crumb {
        name: if name == "/" {
            "/".into()
        } else {
            format!("{name}/")
        },
        url: String::new(),
    }];
    for (index, part) in parts.iter().enumerate() {
        breadcrumbs.push(Crumb {
            name: format!("{part}/"),
            url: format!("{}/", parts[..=index].join("/")),
        });
    }
    breadcrumbs
}

fn row(entry: cap_std::fs::DirEntry, dir: &str) -> io::Result<Option<FileRow>> {
    let name = entry.file_name();
    let Some(name) = name.to_str() else {
        return Ok(None);
    };
    if matches!(name, ".DS_Store" | ".git") {
        return Ok(None);
    }
    let metadata = entry.metadata()?;
    let kind = metadata.file_type();
    let (base, ext, kind, size) = if kind.is_dir() {
        (format!("{name}/"), path_ext(name), "folder", None)
    } else if kind.is_file() {
        let ext = path_ext(name);
        (
            name.to_owned(),
            if ext.is_empty() {
                "txt".into()
            } else {
                ext.trim_start_matches('.').to_owned()
            },
            "file",
            Some(human_size(metadata.len())),
        )
    } else {
        return Ok(None);
    };
    // Match the listing's path/token schema without identifying host directories.
    let file_name = Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(name);
    let relative = format!("{}/{base}", dir.trim_end_matches('/'));
    Ok(Some(FileRow {
        root: Some("/"),
        dir: Some(dir.into()),
        title: base.clone(),
        base,
        ext,
        name: Some(file_name.into()),
        relative,
        kind,
        size,
    }))
}

fn path_ext(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|part| part.to_str())
        .filter(|part| !part.is_empty())
        .map_or_else(String::new, |part| format!(".{part}"))
}

fn human_size(size: u64) -> String {
    let mut size = size as f64;
    let mut units = ["B", "KB", "MB", "GB", "TB", "PB"].into_iter();
    let mut unit = units.next().expect("byte units");
    while size >= 1024. {
        let Some(next) = units.next() else { break };
        size /= 1024.;
        unit = next;
    }
    format!("{} {unit}", size.round() as u64)
}

const INDEX_STYLE: &str = r#"
body{margin:0;padding:30px;background:#fff;color:#000;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;-webkit-font-smoothing:antialiased}
main{max-width:920px}header{display:flex;justify-content:space-between;flex-wrap:wrap}
h1,header h1 a{font-size:18px;font-weight:500;margin-top:0;color:#000}
h1 i{font-style:normal}a{text-decoration:none}ul{margin:0 0 0 -2px;padding:20px 0 0}
ul li{list-style:none;font-size:14px;display:flex;justify-content:space-between}
ul a{color:#000;padding:10px 5px;margin:0 -5px;white-space:nowrap;overflow:hidden;display:block;width:100%;text-overflow:ellipsis}
ul a:hover{text-decoration:underline}
ul a::before{content:"";display:inline-block;vertical-align:middle;margin-right:12px;border:1px solid;width:12px;height:16px;border-radius:2px}
ul a.folder::before{width:16px;height:12px;margin-right:8px}ul a.directory::before{content:"↰";border:0}
::selection{background-color:#79ffe1;color:#000}
@media(min-width:768px){ul{display:flex;flex-wrap:wrap}ul li{width:230px;padding-right:20px}}
@media(min-width:992px){body{padding:45px}h1,header h1 a{font-size:15px}ul li{font-size:13px;box-sizing:border-box;justify-content:flex-start}}
"#;

fn html(listing: &Listing) -> String {
    let mut page = format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Files within {}</title><style>{INDEX_STYLE}</style></head><body><main><header><h1><i>Index of&nbsp;</i>"#,
        escape(&listing.directory),
    );
    for crumb in &listing.paths {
        let _ = write!(
            page,
            r#" <a href="{}">{}</a>"#,
            link(&crumb.url),
            escape(&crumb.name)
        );
    }
    page.push_str(r#"</h1></header><ul id="files">"#);
    for row in &listing.files {
        let _ = write!(
            page,
            r#"<li><a href="{}" title="{}" class="{} {}">{}</a></li>"#,
            link(&row.relative),
            escape(&row.title),
            row.kind,
            escape(&row.ext),
            escape(&row.base),
        );
    }
    page.push_str("</ul></main></body></html>");
    page
}

fn link(value: &str) -> String {
    let parts: Vec<_> = value.split('/').filter(|part| !part.is_empty()).collect();
    let mut link = uri_path(&parts);
    if !parts.is_empty() && value.ends_with('/') {
        link.push('/');
    }
    link
}

fn escape(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(c),
        }
    }
    output
}

const ERROR_STYLE: &str = r#"
body{margin:0;color:#000;background:#fff;font:14px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;-webkit-font-smoothing:antialiased;text-rendering:optimizeLegibility}
main,section{display:flex;justify-content:center;align-items:center;flex-direction:column}
main{min-height:100vh}section span{font-size:24px;font-weight:500;border-bottom:1px solid #eaeaea;text-align:center;padding-bottom:20px;width:100px}
section p{margin:20px 0 0}
@media(min-width:768px){section{height:40px;flex-direction:row}section span,section p{height:100%;line-height:40px}section span{border-bottom:0;border-right:1px solid #eaeaea;padding:0 20px 0 0;width:auto}section p{margin:0;padding-left:20px}}
"#;

pub(super) fn error_page(status: u16, message: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{status}</title><style>{ERROR_STYLE}</style></head><body><main><section><span>{status}</span><p>{}</p></section></main></body></html>"#,
        escape(message),
    )
}
