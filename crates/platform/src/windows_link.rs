//! Directory junctions for FlyEnv's Windows command bindings. No cmd.exe
//! interpolation, no executable discovery, no elevated creation.
use std::io;

fn drive(value: &str) -> Option<char> {
    let b = value.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
        .then(|| char::from(b[0].to_ascii_uppercase()))
}

fn supports(env: &str, install: &str, mut ntfs: impl FnMut(char) -> bool) -> bool {
    let (Some(source), Some(target)) = (drive(env), drive(install)) else {
        return false;
    };
    ntfs(source) && (source == target || ntfs(target))
}

fn record(target: &str) -> io::Result<Vec<u8>> {
    if drive(target).is_none() || target.contains('\0') {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let substitute: Vec<u16> = format!(r"\??\{target}").encode_utf16().collect();
    let print: Vec<u16> = target.encode_utf16().collect();
    let size = 16 + 2 * (substitute.len() + print.len() + 2);
    if size > 16 * 1024 {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let mut data = Vec::with_capacity(size);
    // REPARSE_DATA_BUFFER for IO_REPARSE_TAG_MOUNT_POINT. Offsets and
    // lengths are measured in bytes relative to the path buffer.
    data.extend(0xa0000003u32.to_le_bytes());
    for v in [
        size - 8,
        0,
        0,
        substitute.len() * 2,
        (substitute.len() + 1) * 2,
        print.len() * 2,
    ] {
        data.extend((v as u16).to_le_bytes());
    }
    for unit in substitute.into_iter().chain([0]).chain(print).chain([0]) {
        data.extend(unit.to_le_bytes());
    }
    Ok(data)
}

#[cfg(windows)]
pub fn supported(env: &str, install: &str) -> bool {
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    supports(env, install, |letter| {
        let root = [letter as u16, 58, 92, 0];
        let mut fs = [0u16; 64];
        // SAFETY: root is terminated and fs is a writable array of 64
        // wide characters. The remaining optional outputs are unused.
        let ok = unsafe {
            GetVolumeInformationW(
                root.as_ptr(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                fs.as_mut_ptr(),
                fs.len() as u32,
            )
        };
        ok != 0
            && String::from_utf16_lossy(&fs[..fs.iter().position(|c| *c == 0).unwrap_or(fs.len())])
                .eq_ignore_ascii_case("NTFS")
    })
}

#[cfg(windows)]
pub fn create(directory: &std::path::Path, target: &str) -> io::Result<()> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::{
        Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT},
        System::IO::DeviceIoControl,
    };
    let input = record(target)?;
    std::fs::create_dir(directory)?;
    let result = (|| {
        let file = std::fs::File::options()
            .write(true)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(directory)?;
        let mut returned = 0;
        // SAFETY: synchronous FSCTL_SET_REPARSE_POINT on an exclusively
        // opened directory. input and returned remain live during the call.
        let ok = unsafe {
            DeviceIoControl(
                file.as_raw_handle(),
                0x000900a4,
                input.as_ptr().cast(),
                input.len() as u32,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    })();
    if result.is_err() {
        // Never recursively remove the tree behind a changed junction.
        let _ = std::fs::remove_dir(directory);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_drive_is_probed_once_and_unknown_or_remote_volumes_fall_back() {
        let mut seen = vec![];
        assert!(supports(r"c:\env", r"C:\app", |d| {
            seen.push(d);
            true
        }));
        assert_eq!(seen, ['C']);
        assert!(!supports(r"c:\env", r"D:\app", |d| d == 'C'));
        assert!(!supports(r"c:\env", r"\\server\share", |_| panic!(
            "remote probe"
        )));
    }
    #[test]
    fn mount_record_uses_utf16_offsets_and_never_uses_shell_syntax() {
        let target = r"C:\开发 & %tools% 😀";
        let bytes = record(target).unwrap();
        let word = |at| u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize;
        assert_eq!(word(4), bytes.len() - 8);
        assert_eq!(word(8), 0);
        assert_eq!(word(12), word(10) + 2);
        let sub: Vec<_> = format!(r"\??\{target}")
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(&bytes[16..16 + word(10)], sub);
        assert_eq!(word(14), target.encode_utf16().count() * 2);
        assert!(record("relative").is_err());
        assert!(record(&format!("C:\\{}", "z".repeat(5000))).is_err());
    }
}
