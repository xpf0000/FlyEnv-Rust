//! Create a private credential with a protected user/SYSTEM DACL before
//! writing any bytes. Validate the opened handle, not a later pathname.
use std::{
    ffi::c_void,
    fs::File,
    io,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::{ERROR_SUCCESS, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE, LocalFree},
    Security::{
        Authorization::{
            ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
            ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
            SE_FILE_OBJECT,
        },
        DACL_SECURITY_INFORMATION, GetTokenInformation, OWNER_SECURITY_INFORMATION,
        SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
    },
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, CREATE_NEW, CreateFileW, FILE_ATTRIBUTE_DIRECTORY,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        GetFileInformationByHandle, OPEN_EXISTING,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

mod desktop;
pub use desktop::check_desktop_executable;

const INFO: u32 = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;

struct Local(*mut c_void);
impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: a successful Win32 conversion or GetSecurityInfo returned
        // this allocation for the caller to release once with LocalFree.
        unsafe {
            LocalFree(self.0);
        }
    }
}
fn denied() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Invalid private credential permissions or file identity",
    )
}

fn owner_sid() -> io::Result<String> {
    // The pointer-aligned stack buffer fits TOKEN_USER and a SECURITY_MAX_SID_SIZE SID.
    // SAFETY: OwnedHandle closes the token. Only read the buffer after a successful query.
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = OwnedHandle::from_raw_handle(token);
        let mut data = [0usize; 64];
        let mut length = 0;
        if GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            data.as_mut_ptr().cast(),
            size_of_val(&data) as u32,
            &mut length,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let sid = (*data.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        sid_string(sid)
    }
}

fn sid_string(sid: windows_sys::Win32::Security::PSID) -> io::Result<String> {
    // SAFETY: callers borrow a SID from a live Windows token or descriptor.
    // The converted text has its own lifetime, released by Local.
    unsafe {
        let mut string = null_mut();
        if ConvertSidToStringSidW(sid, &mut string) == 0 {
            return Err(io::Error::last_os_error());
        }
        let _text = Local(string.cast());
        // ConvertSidToStringSidW guarantees a NUL-terminated string.
        let mut len = 0;
        while *string.add(len) != 0 {
            len += 1;
        }
        String::from_utf16(std::slice::from_raw_parts(string, len)).map_err(|_| denied())
    }
}

fn descriptor() -> io::Result<Local> {
    let user = owner_sid()?;
    let sddl = format!("O:{user}D:P(A;;FA;;;SY)(A;;FA;;;{user})\0")
        .encode_utf16()
        .collect::<Vec<_>>();
    let mut value = null_mut();
    // SAFETY: the input is terminated, with a SID produced by Windows.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut value,
            null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(Local(value))
}

fn describe(sd: &Local) -> io::Result<String> {
    let mut length = 0;
    let mut text = null_mut();
    // SAFETY: sd is a live Local allocation holding a security descriptor.
    // The returned length is the UTF-16 buffer length including the NUL.
    unsafe {
        if ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd.0,
            SDDL_REVISION_1,
            INFO,
            &mut text,
            &mut length,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let _owner = Local(text.cast());
        let text = String::from_utf16(std::slice::from_raw_parts(text, length as usize))
            .map_err(|_| denied())?;
        // NTFS may mark an already protected DACL as auto-inherited. No
        // inherited ACE, extra grant or different owner can pass this check.
        Ok(text.trim_end_matches('\0').replace("D:PAI(", "D:P("))
    }
}

fn metadata(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let handle = file.as_raw_handle();
    let mut data = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the borrowed handle stays live and the writable output has
    // the exact layout required by the filesystem API.
    if unsafe { GetFileInformationByHandle(handle, &mut data) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(data)
}

fn regular(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let data = metadata(file)?;
    if data.nNumberOfLinks != 1
        || data.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        return Err(denied());
    }
    Ok(data)
}

/// Use the same volume and file index representation as the signed reader.
pub fn file_identity(file: &File) -> io::Result<String> {
    let data = regular(file)?;
    Ok(format!(
        "{:08x}{:08x}{:08x}",
        data.dwVolumeSerialNumber, data.nFileIndexHigh, data.nFileIndexLow
    ))
}
fn check(file: &File, expected: Option<&Local>) -> io::Result<()> {
    regular(file)?;
    let handle = file.as_raw_handle();
    if let Some(expected) = expected {
        let mut sd = null_mut();
        // SAFETY: request a single LocalFree-owned descriptor, no borrowed
        // sub-pointers. The handle has READ_CONTROL through GENERIC_READ.
        let code = unsafe {
            GetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                INFO,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
                &mut sd,
            )
        };
        if code != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(code as i32));
        }
        if describe(&Local(sd))? != describe(expected)? {
            return Err(denied());
        }
    }
    Ok(())
}

fn access(path: &Path, create: bool, private: bool) -> io::Result<File> {
    let mut name = path.as_os_str().encode_wide().collect::<Vec<_>>();
    if !path.is_absolute() || name.contains(&0) {
        return Err(denied());
    }
    name.push(0);
    let sd = private.then(descriptor).transpose()?;
    let attrs = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.as_ref().map_or(null_mut(), |d| d.0),
        bInheritHandle: 0,
    };
    // SAFETY: name and descriptor remain valid until CreateFileW returns.
    // Creation never replaces an existing file, and has exclusive sharing.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            if create {
                GENERIC_READ | GENERIC_WRITE
            } else {
                GENERIC_READ
            },
            if create { 0 } else { FILE_SHARE_READ },
            if create { &attrs } else { std::ptr::null() },
            if create { CREATE_NEW } else { OPEN_EXISTING },
            FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: this is the unique handle returned by a successful CreateFileW.
    let file = unsafe { File::from_raw_handle(handle) };
    check(&file, sd.as_ref())?;
    Ok(file)
}

pub fn create(path: &Path) -> io::Result<File> {
    access(path, true, true)
}
pub fn open(path: &Path, private: bool) -> io::Result<File> {
    access(path, false, private)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_creation_refuses_existing_files_and_second_names() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("site.key");
        drop(create(&path).unwrap());
        assert!(create(&path).is_err());
        drop(open(&path, true).unwrap());
        std::fs::hard_link(&path, dir.path().join("other")).unwrap();
        assert!(open(&path, true).is_err());
    }
}

/// A not-yet-created image has no file index. Bind its containing
/// directory instead so that replacement cannot redirect a pending save.
pub fn selected_directory_id(path: &Path) -> io::Result<String> {
    let (volume, index) = directory_index(path)?;
    Ok(format!("{volume:08x}{index:016x}"))
}

fn index(info: BY_HANDLE_FILE_INFORMATION) -> (u64, u64) {
    (
        u64::from(info.dwVolumeSerialNumber),
        (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    )
}

pub fn file_index(path: &Path) -> io::Result<(u64, u64)> {
    Ok(index(regular(&open(path, false)?)?))
}

pub fn directory_index(path: &Path) -> io::Result<(u64, u64)> {
    directory_access(path, 0)
}

/// Check the permissions needed to create new WAL segments without touching a live store.
pub fn check_directory_write(path: &Path) -> io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{FILE_ADD_FILE, FILE_TRAVERSE};
    directory_access(path, FILE_ADD_FILE | FILE_TRAVERSE).map(drop)
}

fn directory_access(path: &Path, access: u32) -> io::Result<(u64, u64)> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_WRITE,
    };
    let file = File::options()
        .access_mode(FILE_READ_ATTRIBUTES | access)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_DELETE | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let info = metadata(&file)?;
    if info.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
        != FILE_ATTRIBUTE_DIRECTORY
    {
        return Err(denied());
    }
    Ok(index(info))
}

/// Bind a picker selection even if opening the file for its data is denied.
/// No contents are fetched with this handle.
pub fn selected_stamp(path: &Path) -> io::Result<(String, u64)> {
    file_stamp(&shared_handle(path)?)
}

/// Active services keep their databases open. Request attributes only and
/// allow the owner to keep writing while pinning volume and file index.
pub fn shared_file_index(path: &Path) -> io::Result<(u64, u64)> {
    Ok(index(regular(&shared_handle(path)?)?))
}

pub fn check_file_write(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let prior = shared_file_index(path)?;
    let file = File::options()
        .read(true)
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    if index(regular(&file)?) != prior {
        return Err(denied());
    }
    Ok(())
}

fn shared_handle(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_WRITE,
    };
    File::options()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_DELETE | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

/// Compare an opened reader with the metadata observed before data access.
pub fn file_stamp(file: &File) -> io::Result<(String, u64)> {
    let info = regular(file)?;
    let size = (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow);
    let stamp = format!(
        "{:08x}{:08x}{:08x}.{:08x}{:08x}{size:016x}",
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        info.ftLastWriteTime.dwHighDateTime,
        info.ftLastWriteTime.dwLowDateTime
    );
    Ok((stamp, size))
}

/// Bind deferred cleanup to the exact single-link file checked by the
/// owning module. The receipt itself cannot remove a file at a new path.
pub struct PendingRemoval {
    path: std::path::PathBuf,
    id: String,
    hash: [u8; 32],
}

impl PendingRemoval {
    fn digest(file: &File) -> io::Result<[u8; 32]> {
        use sha2_11::{Digest, Sha256};
        use std::io::Read;
        const MAX: u64 = 256 * 1024;
        let mut hash = Sha256::new();
        let mut reader = file.take(MAX + 1);
        let mut buf = [0u8; 8192];
        let mut size = 0u64;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > MAX {
                return Err(denied());
            }
            hash.update(&buf[..n]);
        }
        Ok(hash.finalize().into())
    }

    pub fn capture(path: &Path) -> io::Result<Self> {
        if path.canonicalize()? != path {
            return Err(denied());
        }
        let file = open(path, false)?;
        Ok(Self {
            path: path.into(),
            id: file_identity(&file)?,
            hash: Self::digest(&file)?,
        })
    }

    fn acquire(self) -> io::Result<File> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::DELETE;
        let file = File::options()
            .access_mode(GENERIC_READ | DELETE)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.path)?;
        if file_identity(&file)? != self.id
            || self.path.canonicalize()? != self.path
            || Self::digest(&file)? != self.hash
        {
            return Err(denied());
        }
        Ok(file)
    }

    pub fn remove(files: Vec<Self>) -> io::Result<()> {
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
        };
        let opened = files
            .into_iter()
            .map(Self::acquire)
            .collect::<io::Result<Vec<_>>>()?;
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
        for file in &opened {
            // SAFETY: all handles are held for this loop. Each was checked
            // again with writers and replacement excluded. No path is reopened.
            if unsafe {
                SetFileInformationByHandle(
                    file.as_raw_handle(),
                    FileDispositionInfo,
                    (&raw const disposition).cast(),
                    size_of::<FILE_DISPOSITION_INFO>() as u32,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn changed_cleanup_member_does_not_remove_any_file() -> io::Result<()> {
    let home = tempfile::tempdir()?;
    let dir = home.path().canonicalize()?;
    let paths = [dir.join("one"), dir.join("two")];
    for path in &paths {
        std::fs::write(path, "original")?;
    }
    let capture = || {
        paths
            .iter()
            .map(|p| PendingRemoval::capture(p))
            .collect::<io::Result<_>>()
    };
    let saved = capture()?;
    std::fs::write(&paths[1], "replaced")?;
    assert!(PendingRemoval::remove(saved).is_err());
    assert!(paths.iter().all(|p| p.is_file()));
    PendingRemoval::remove(capture()?)?;
    assert!(paths.iter().all(|p| !p.exists()));
    Ok(())
}
