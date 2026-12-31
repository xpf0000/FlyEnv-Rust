//! Desktop helpers can predate native receipts. Require the same owner and
//! non-public write access on both the program and its containing directory.
use super::*;
use std::os::windows::fs::OpenOptionsExt;
use windows_sys::Win32::{
    Foundation::GENERIC_ALL,
    Security::{ACCESS_ALLOWED_ACE, ACE_HEADER, GetAce, INHERIT_ONLY_ACE, PSID},
    Storage::FileSystem::{
        DELETE, FILE_APPEND_DATA, FILE_DELETE_CHILD, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_READ_ATTRIBUTES, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA, FILE_WRITE_EA, READ_CONTROL,
        WRITE_DAC, WRITE_OWNER,
    },
    System::SystemServices::{ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE},
};

fn trusted(user: &str, sid: PSID) -> io::Result<bool> {
    if sid.is_null() {
        return Err(denied());
    }
    let name = sid_string(sid)?;
    // The current account, LocalSystem and local Administrators.
    Ok(user == name || matches!(name.as_str(), "S-1-5-18" | "S-1-5-32-544"))
}

fn check_writers(file: &File, user: &str) -> io::Result<()> {
    let mut owner = null_mut();
    let mut dacl = null_mut();
    let mut descriptor = null_mut();
    // SAFETY: the owner and ACL returned here borrow the descriptor, which
    // remains live for every access below and is freed exactly once.
    let code = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            INFO,
            &mut owner,
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut descriptor,
        )
    };
    if code != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(code as i32));
    }
    let _descriptor = Local(descriptor);
    if dacl.is_null() || !trusted(user, owner)? {
        return Err(denied());
    }
    let mutation = GENERIC_ALL
        | GENERIC_WRITE
        | DELETE
        | WRITE_DAC
        | WRITE_OWNER
        | FILE_WRITE_DATA
        | FILE_APPEND_DATA
        | FILE_DELETE_CHILD
        | FILE_WRITE_ATTRIBUTES
        | FILE_WRITE_EA;
    // SAFETY: the live security descriptor owns the non-null ACL from GetSecurityInfo.
    for i in 0..u32::from(unsafe { (*dacl).AceCount }) {
        let mut entry = null_mut();
        // SAFETY: the index is below AceCount and entry receives a borrowed pointer.
        if unsafe { GetAce(dacl, i, &mut entry) } == 0 || entry.is_null() {
            return Err(denied());
        }
        // SAFETY: all ACE types begin with the same header.
        let header = unsafe { &*entry.cast::<ACE_HEADER>() };
        if u32::from(header.AceFlags) & INHERIT_ONLY_ACE != 0
            || u32::from(header.AceType) == ACCESS_DENIED_ACE_TYPE
        {
            continue;
        }
        if u32::from(header.AceType) != ACCESS_ALLOWED_ACE_TYPE
            || usize::from(header.AceSize) < size_of::<ACCESS_ALLOWED_ACE>()
        {
            return Err(denied());
        }
        // SAFETY: the OS validated this standard ACE and the SID begins at
        // SidStart. It is used only while the descriptor remains live.
        let allow = unsafe { &*entry.cast::<ACCESS_ALLOWED_ACE>() };
        if allow.Mask & mutation != 0
            && !trusted(user, (&raw const allow.SidStart).cast_mut().cast())?
        {
            return Err(denied());
        }
    }
    Ok(())
}

pub fn check_desktop_executable(directory: &Path, bin: &Path) -> io::Result<()> {
    if bin.parent() != Some(directory)
        || directory.canonicalize()? != directory
        || bin.canonicalize()? != bin
    {
        return Err(denied());
    }
    let user = owner_sid()?;
    let dir = File::options()
        .access_mode(FILE_READ_ATTRIBUTES | READ_CONTROL)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(directory)?;
    if index(metadata(&dir)?) != directory_index(directory)? {
        return Err(denied());
    }
    check_writers(&dir, &user)?;
    check_writers(&open(bin, false)?, &user)
}
