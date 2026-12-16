use super::*;
use flyenv_core::files::{checked_private_file, save_private_config};
use flyenv_module_api::files::ConfigFile;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
};
const LIMIT: usize = 1024 * 1024;
pub(super) const ACTIVE: &str = "pure-ftpd.conf";
pub(super) const DEFAULT: &str = "pure-ftpd.conf.default";
// Match the editor's BOM handling and revision over the raw bytes. Open once
// so a replacement FIFO cannot block startup between validation and reading.
fn read_document(path: PathBuf) -> Result<ConfigFile> {
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK)
        .open(&path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(Error::new(
            "ownership",
            "Invalid Pure-FTPd configuration file",
        ));
    }
    let oversized = || Error::new("config", "FTP configuration exceeds 1 MiB");
    if meta.len() > LIMIT as u64 {
        return Err(oversized());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Err(oversized());
    }
    let text = match bytes.as_slice() {
        [0xff, 0xfe, rest @ ..] | [0xfe, 0xff, rest @ ..] => {
            let (units, trailing) = rest.as_chunks::<2>();
            if !trailing.is_empty() {
                return Err(Error::new("encoding", "Incomplete UTF-16 code unit"));
            }
            let units = units.iter().map(|&pair| {
                if bytes[0] == 0xff {
                    u16::from_le_bytes(pair)
                } else {
                    u16::from_be_bytes(pair)
                }
            });
            char::decode_utf16(units)
                .collect::<std::result::Result<String, _>>()
                .map_err(|e| Error::new("encoding", e))?
        }
        raw => std::str::from_utf8(raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw))
            .map_err(|e| Error::new("encoding", e))?
            .to_owned(),
    };
    if text.len() > LIMIT {
        return Err(oversized());
    }
    Ok(ConfigFile {
        path,
        text,
        revision: format!("{:x}", Sha256::digest(&bytes)),
    })
}
impl PureFtpd {
    pub(super) fn init_config(&self) -> Result<()> {
        let root = &self.owner.path;
        if root.join(ACTIVE).try_exists()? || root.join(ACTIVE).is_symlink() {
            checked_private_file(&root.join(ACTIVE), root)?;
            return Ok(());
        }
        let dir = root
            .to_str()
            .filter(|v| !v.contains(['\r', '\n']))
            .ok_or_else(|| Error::new("path", "Invalid FTP directory"))?;
        let template = include_str!("pure-ftpd.conf").replace("##DIR##", dir);
        for name in [DEFAULT, ACTIVE] {
            let file = root.join(name);
            if !file.try_exists()? && !file.is_symlink() {
                let mut temp = tempfile::NamedTempFile::new_in(root)?;
                temp.write_all(template.as_bytes())?;
                temp.as_file().sync_all()?;
                temp.persist_noclobber(&file).map_err(|e| e.error)?;
            }
            checked_private_file(&file, root)?;
        }
        Ok(())
    }
    pub(super) fn document(&self, name: &str) -> Result<ConfigFile> {
        let root = &self.owner.path;
        let path = checked_private_file(&root.join(name), root)?;
        read_document(path)
    }
    pub(super) fn port(&self) -> Result<u16> {
        if !self.owner.path.join(ACTIVE).try_exists()? {
            return Ok(21);
        }
        let file = self.document(ACTIVE)?;
        Ok(file
            .text
            .lines()
            .find_map(|line| {
                let mut parts = line.split_whitespace();
                if !parts.next()?.eq_ignore_ascii_case("Bind") {
                    return None;
                }
                let binding = parts.next()?;
                binding
                    .rsplit_once(',')?
                    .1
                    .parse::<u16>()
                    .ok()
                    .filter(|v| *v > 0)
            })
            .unwrap_or(21))
    }
    pub(super) fn launch_config(&self) -> Result<String> {
        self.init_config()?;
        Ok(self.document(ACTIVE)?.text)
    }
}
impl ConfigProvider for PureFtpd {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.init_config()?;
        self.document(ACTIVE)
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        self.init_config()?;
        if !self.owner.path.join(DEFAULT).try_exists()? {
            return Ok(None);
        }
        Ok(Some(self.document(DEFAULT)?.text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        if text.len() > LIMIT || text.contains('\0') {
            return Err(Error::new("config", "Invalid FTP configuration"));
        }
        save_private_config(
            &self.owner.path.join(ACTIVE),
            &self.owner.path,
            text,
            revision,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn bounded_config_matches_editor_revision_and_decoding() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path().canonicalize()?;
        let file = root.join(ACTIVE);
        for raw in [
            b"Bind".as_slice(),
            b"\xef\xbb\xbfBind",
            b"\xff\xfeB\0",
            b"\xfe\xff\0B",
        ] {
            fs::write(&file, raw)?;
            assert_eq!(
                read_document(file.clone())?,
                flyenv_core::files::read_config(&file, &root)?
            );
        }
        fs::write(&file, b"\xff\xfeB")?;
        assert_eq!(read_document(file.clone()).unwrap_err().code, "encoding");
        fs::write(&file, vec![b'a'; LIMIT])?;
        assert_eq!(read_document(file.clone())?.text.len(), LIMIT);
        fs::write(&file, vec![b'a'; LIMIT + 1])?;
        assert_eq!(read_document(file).unwrap_err().code, "config");
        Ok(())
    }

    #[test]
    fn swapped_config_links_and_fifo_are_rejected_on_open() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path().canonicalize()?;
        let file = root.join(ACTIVE);
        let other = root.join(DEFAULT);
        fs::write(&other, "Bind 127.0.0.1,21")?;
        symlink(&other, &file)?;
        assert!(read_document(file.clone()).is_err());
        fs::remove_file(&file)?;
        fs::hard_link(&other, &file)?;
        assert!(read_document(file.clone()).is_err());
        fs::remove_file(&file)?;
        let name = std::ffi::CString::new(file.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: the temporary path is NUL-terminated and valid through mkfifo.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        assert_eq!(read_document(file).unwrap_err().code, "ownership");
        Ok(())
    }
}
