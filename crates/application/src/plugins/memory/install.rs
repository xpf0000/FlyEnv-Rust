//! Original rules-installer.ts. Only the two bundled texts may be appended.
use rustix::fs::{Mode, OFlags, open};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

const START: &str = "<!-- flyenv-ai-memory:start -->";
const END: &str = "<!-- flyenv-ai-memory:end -->";
const INVALID: &str = "rules_invalid";
const UNAVAILABLE: &str = "rules_unavailable";
type Outcome<T> = Result<T, &'static str>;

pub(super) fn run(args: &[Value]) -> Value {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    match install(args, &home, |key| {
        std::env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }) {
        Ok(data) => json!({"outcome":"success","data":data}),
        Err(error) => json!({"outcome":"failed","error_code":error}),
    }
}

fn install(args: &[Value], home: &Path, env: impl Fn(&str) -> Option<PathBuf>) -> Outcome<Value> {
    let [Value::String(client), Value::String(lang), rest @ ..] = args else {
        return Err(INVALID);
    };
    let (base, mut file) = match client.as_str() {
        "claudeCode" => (
            env("CLAUDE_CONFIG_DIR").unwrap_or_else(|| home.join(".claude")),
            "CLAUDE.md",
        ),
        "codex" => (
            env("CODEX_HOME").unwrap_or_else(|| home.join(".codex")),
            "AGENTS.md",
        ),
        "antigravity" => (
            env("GEMINI_HOME").unwrap_or_else(|| home.join(".gemini")),
            "GEMINI.md",
        ),
        "copilotCli" => (
            env("COPILOT_HOME")
                .or_else(|| env("COPILOT_CONFIG_DIR"))
                .unwrap_or_else(|| home.join(".copilot")),
            "copilot-instructions.md",
        ),
        "openCode" => (
            env("OPENCODE_CONFIG_DIR").unwrap_or_else(|| {
                env("XDG_CONFIG_HOME")
                    .unwrap_or_else(|| home.join(".config"))
                    .join("opencode")
            }),
            "AGENTS.md",
        ),
        "kimi" => (
            env("KIMI_CODE_HOME").unwrap_or_else(|| home.join(".kimi-code")),
            "AGENTS.md",
        ),
        _ => return Err(INVALID),
    };
    let dir = match rest {
        [] => base,
        [Value::String(path)] if Path::new(path).is_absolute() && Path::new(path).is_dir() => {
            let dir = fs::canonicalize(path).map_err(|_| UNAVAILABLE)?;
            if client == "copilotCli" {
                dir.join(".github")
            } else {
                dir
            }
        }
        _ => return Err("rules_invalid_project"),
    };
    if !dir.is_absolute() {
        return Err(INVALID);
    }
    if client == "codex"
        && dir
            .join("AGENTS.override.md")
            .try_exists()
            .map_err(|_| UNAVAILABLE)?
    {
        file = "AGENTS.override.md";
    }
    let path = dir.join(file);
    fs::create_dir_all(dir).map_err(|_| UNAVAILABLE)?;
    let limit = if client == "codex" {
        32 * 1024
    } else {
        1024 * 1024
    };
    append(&path, super::rules(lang == "zh"), limit)
}

fn append(path: &Path, rules: &str, limit: u64) -> Outcome<Value> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => (),
        Err(e) if e.kind() == ErrorKind::NotFound => (),
        _ => return Err(UNAVAILABLE),
    }
    let flags = OFlags::RDWR
        | OFlags::CREATE
        | OFlags::APPEND
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::CLOEXEC;
    let mut file = File::from(open(path, flags, Mode::RUSR | Mode::WUSR).map_err(|_| UNAVAILABLE)?);
    // Serialize by inode including callers using different paths to the same file.
    let start = std::time::Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock)
                if start.elapsed() < std::time::Duration::from_millis(500) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            _ => return Err(UNAVAILABLE),
        }
    }
    let opened = file.metadata().map_err(|_| UNAVAILABLE)?;
    let named = fs::symlink_metadata(path).map_err(|_| UNAVAILABLE)?;
    if !opened.is_file()
        || !named.is_file()
        || opened.dev() != named.dev()
        || opened.ino() != named.ino()
        || opened.len() > limit
    {
        return Err(UNAVAILABLE);
    }
    let mut prior = String::new();
    let size = (&file)
        .take(limit + 1)
        .read_to_string(&mut prior)
        .map_err(|_| UNAVAILABLE)? as u64;
    if size > limit {
        return Err(UNAVAILABLE);
    }
    let starts = prior.matches(START).count();
    let ends = prior.matches(END).count();
    if starts + ends != 0 {
        if starts != 1 || ends != 1 || prior.find(END) < prior.find(START) {
            return Err(INVALID);
        }
        return Ok(json!({"path":path,"unchanged":true}));
    }
    let prefix = if prior.is_empty() || prior.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let block = format!("{prefix}\n{START}\n{}\n{END}\n", rules.trim());
    if size + block.len() as u64 > limit {
        return Err("rules_too_large");
    }
    file.write_all(block.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|_| UNAVAILABLE)?;
    Ok(json!({"path":path}))
}
#[cfg(test)]
mod tests;
