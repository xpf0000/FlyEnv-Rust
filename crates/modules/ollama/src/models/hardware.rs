//! Only capacity figures cross the bridge. The full system report stays local.
use flyenv_platform::command::isolated_output;
use flyenv_shared::Result;
use serde::Serialize;
use serde_json::Value;
use std::{process::Command, time::Duration};

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct Hardware {
    ram_mib: u32,
    vram_mib: u32,
}
fn output(program: &str, args: &[&str]) -> Option<Vec<u8>> {
    let out = isolated_output(
        Command::new(program).args(args),
        Duration::from_secs(12),
        || Ok(()),
    )
    .ok()?;
    out.status.success().then_some(out.stdout)
}
fn capacity(s: &str) -> u32 {
    let text = s.trim().to_ascii_uppercase();
    let Some(pos) = text.find(|c: char| !(c.is_ascii_digit() || c == '.')) else {
        return 0;
    };
    let Ok(value) = text[..pos].parse::<f64>() else {
        return 0;
    };
    let factor = match text[pos..].split_whitespace().next() {
        Some("TB") => 1048576.,
        Some("GB") => 1024.,
        Some("MB") => 1.,
        Some("KB") => 1. / 1024.,
        _ => return 0,
    };
    (factor * value).round() as u32
}
fn parse(data: &Value, total: u32, nvidia: u32) -> Hardware {
    let values = |key: &str| data[key].as_array().into_iter().flatten();
    let ram_mib = values("SPMemoryDataType")
        .map(|row| {
            capacity(
                row["SPMemoryDataType"]
                    .as_str()
                    .or_else(|| row["dimm_size"].as_str())
                    .unwrap_or_default(),
            )
        })
        .fold(0u32, u32::saturating_add);
    let gpu = values("SPDisplaysDataType")
        .map(|row| {
            let name = row["sppci_model"]
                .as_str()
                .or_else(|| row["_name"].as_str())
                .unwrap_or_default();
            let size = capacity(row["spdisplays_vram"].as_str().unwrap_or_default());
            if size == 0 && name.to_ascii_lowercase().starts_with("apple m") {
                total
            } else {
                size
            }
        })
        .max()
        .unwrap_or_default();
    Hardware {
        ram_mib,
        vram_mib: if nvidia > 0 { nvidia } else { gpu },
    }
}
pub(super) fn read() -> Result<Hardware> {
    let data = output(
        "/usr/sbin/system_profiler",
        &["SPMemoryDataType", "SPDisplaysDataType", "-json"],
    )
    .and_then(|raw| serde_json::from_slice(&raw).ok())
    .unwrap_or_default();
    let total = output("/usr/sbin/sysctl", &["-n", "hw.memsize"])
        .and_then(|raw| String::from_utf8_lossy(&raw).trim().parse::<u64>().ok())
        .unwrap_or_default();
    let nvidia = if cfg!(target_arch = "x86_64") {
        output(
            "nvidia-smi",
            &["--query-gpu=memory.total", "--format=csv,noheader,nounits"],
        )
        .and_then(|raw| {
            String::from_utf8_lossy(&raw)
                .lines()
                .filter_map(|line| line.trim().parse().ok())
                .max()
        })
        .unwrap_or_default()
    } else {
        0
    };
    Ok(parse(&data, (total >> 20) as u32, nvidia))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unified_memory_and_gpu_priority() {
        let data = serde_json::json!({"SPMemoryDataType":[{"dimm_size":"8GB"},{"dimm_size":"8 GB"}],"SPDisplaysDataType":[{"sppci_model":"Apple M2 Pro"}]});
        let result = parse(&data, 16384, 0);
        assert_eq!((result.ram_mib, result.vram_mib), (16384, 16384));
        assert_eq!(parse(&data, 16384, 8192).vram_mib, 8192);
    }
}
