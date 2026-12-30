use flyenv_shared::{Error, Result};
use regex::bytes::Regex;
use std::path::Path;
use std::{
    fs::File,
    io::{self, Read},
    sync::LazyLock,
};

// A PHAR can contain arbitrary binary data. Search for the exact Composer
// constant without running PHP, including a declaration split across reads.
pub(super) fn read_version(path: &Path, check: impl Fn() -> io::Result<()>) -> Result<String> {
    static VERSION: LazyLock<std::result::Result<Regex, regex::Error>> = LazyLock::new(|| {
        Regex::new(r"public const VERSION = '([0-9]{1,5}(?:\.[0-9]{1,5}){1,4})';")
    });
    const OVERLAP: usize = 64;
    let pattern = VERSION
        .as_ref()
        .map_err(|error| Error::new("version", error))?;
    let mut file = File::open(path)?;
    let mut buffer = vec![0; 64 * 1024];
    let mut start = 0;
    loop {
        check()?;
        let read = file.read(&mut buffer[start..])?;
        if read == 0 {
            return Err(Error::new(
                "version",
                "Composer version declaration not found",
            ));
        }
        let end = start + read;
        if let Some(match_) = pattern.captures(&buffer[..end]) {
            return Ok(String::from_utf8_lossy(&match_[1]).into_owned());
        }
        start = end.min(OVERLAP);
        buffer.copy_within(end - start..end, 0);
    }
}
