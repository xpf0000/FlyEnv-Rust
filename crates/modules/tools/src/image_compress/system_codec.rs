use super::codec::problem;
use flyenv_shared::Result;
use image::DynamicImage;

#[cfg(target_os = "macos")]
fn convert(input: &[u8], from: &str, to: &str, quality: Option<u32>) -> Result<Vec<u8>> {
    use std::{
        fs,
        io::Read,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let work = tempfile::tempdir()?;
    let source = work.path().join(format!("source.{from}"));
    let output = work.path().join(format!("output.{to}"));
    fs::write(&source, input)?;
    let mut command = if to == "avif" {
        let exe = [
            "/opt/homebrew/bin/avifenc",
            "/opt/local/bin/avifenc",
            "/usr/local/bin/avifenc",
        ]
        .into_iter()
        .find(|path| std::path::Path::new(path).is_file())
        .ok_or_else(|| problem("Lossless AVIF requires libavif (avifenc)"))?;
        let mut command = Command::new(exe);
        command
            .args([
                "--lossless",
                "--jobs",
                "2",
                "--speed",
                &quality.unwrap_or(6).to_string(),
            ])
            .arg(&source);
        command
    } else {
        let mut command = Command::new("/usr/bin/sips");
        command.args(["-s", "format", to]);
        if let Some(quality) = quality {
            command.args(["-s", "formatOptions", &quality.to_string()]);
        }
        command.arg(source).arg("--out");
        command
    };
    let mut child = command
        .arg(&output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(problem(format!("macOS could not convert {from} to {to}")));
            }
            break;
        }
        if started.elapsed() >= Duration::from_secs(30) {
            child.kill()?;
            child.wait()?;
            return Err(problem("Image conversion timed out"));
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    let mut bytes = Vec::new();
    fs::File::open(output)?
        .take(super::INPUT_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() as u64 > super::INPUT_LIMIT {
        return Err(problem("Image conversion produced an invalid size"));
    }
    Ok(bytes)
}

#[cfg(target_os = "macos")]
pub(super) fn decode(input: &[u8], format: &str) -> Result<DynamicImage> {
    let bytes = convert(
        input,
        if format == "heif" { "heic" } else { format },
        "png",
        None,
    )?;
    super::codec::reader(&bytes)?.decode().map_err(problem)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn decode(_input: &[u8], format: &str) -> Result<DynamicImage> {
    Err(problem(format!(
        "{format} decoding is unavailable on this platform"
    )))
}

#[cfg(target_os = "macos")]
pub(super) fn encode_heif(png: &[u8], quality: u32) -> Result<Vec<u8>> {
    convert(png, "png", "heic", Some(quality))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn encode_heif(_png: &[u8], _quality: u32) -> Result<Vec<u8>> {
    Err(problem("HEIF encoding is unavailable on this platform"))
}

pub(super) fn lossless_avif(png: &[u8], speed: u8) -> Result<Vec<u8>> {
    #[cfg(target_os = "macos")]
    return convert(png, "png", "avif", Some(speed.into()));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (png, speed);
        Err(problem("Lossless AVIF is unavailable on this platform"))
    }
}
