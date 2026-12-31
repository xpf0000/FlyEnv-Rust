//! Only probe stopped members. Recognize bbolt meta pages and the three
//! leading etcd WAL records without replaying, repairing or rewriting them.
use super::*;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn available(data: &Path) -> Result<()> {
    inspect(data, |path, kind| {
        let file = open_read(path)?;
        let busy = || Error::new("inUse", format!("The original etcd {kind} is in use"));
        file.try_lock().map_err(|_| busy())?;
        // Linux etcd also uses open-file-description locks for WALs.
        #[cfg(target_os = "linux")]
        if kind == "WAL" {
            use rustix::fs::{FlockOperation, fcntl_lock};
            fcntl_lock(&file, FlockOperation::NonBlockingLockShared).map_err(|_| busy())?;
        }
        Ok(file)
    })
}

pub(super) fn inspect(data: &Path, open: impl Fn(&Path, &str) -> Result<fs::File>) -> Result<()> {
    let db = data.join("member/snap/db");
    let mut file = open(&db, "database")?;
    let page = meta(&mut file, 0, data)?;
    file.seek(SeekFrom::Start(u64::from(page)))?;
    if meta(&mut file, 1, data)? != page {
        return Err(unverified(data));
    }
    let mut found = false;
    for item in fs::read_dir(data.join("member/wal"))? {
        check_active()?;
        let path = item?.path();
        if path.extension().is_none_or(|ext| ext != "wal") {
            continue;
        }
        let segment = path
            .file_stem()
            .and_then(|n| n.to_str())
            .and_then(|s| s.split_once('-'));
        let (seq, start) = segment.ok_or_else(|| unverified(data))?;
        if ![seq, start]
            .iter()
            .all(|s| s.len() == 16 && s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')))
        {
            return Err(unverified(data));
        }
        let mut wal = open(&path, "WAL")?;
        record(&mut wal, 4, data)?;
        record(&mut wal, 1, data)?;
        // Create starts with an empty snapshot. A cut persists the Raft state.
        let first = seq == "0000000000000000";
        record(&mut wal, if first { 5 } else { 3 }, data)?;
        found = true;
    }
    if !found {
        return Err(unverified(data));
    }
    Ok(())
}

fn meta(file: &mut fs::File, id: u64, data: &Path) -> Result<u32> {
    let mut bytes = [0_u8; 64];
    file.read_exact(&mut bytes).map_err(|_| unverified(data))?;
    let page = u32::from_le_bytes(bytes[24..28].try_into().map_err(|_| unverified(data))?);
    // bbolt's high-water mark is the first unallocated page. A file can
    // retain both meta headers and its inode after an in-place truncation.
    let root = u64::from_le_bytes(bytes[32..40].try_into().map_err(|_| unverified(data))?);
    let freelist = u64::from_le_bytes(bytes[48..56].try_into().map_err(|_| unverified(data))?);
    let high = u64::from_le_bytes(bytes[56..64].try_into().map_err(|_| unverified(data))?);
    if bytes[..8] != id.to_le_bytes()
        || bytes[8..10] != 4_u16.to_le_bytes()
        || bytes[16..20] != 0xed0cdaed_u32.to_le_bytes()
        || bytes[20..24] != 2_u32.to_le_bytes()
        || !page.is_power_of_two()
        || page < bytes.len() as u32
        || high < 4
        || high > file.metadata()?.len() / u64::from(page)
        || !(2..high).contains(&root)
        || (freelist != u64::MAX && (!(2..high).contains(&freelist) || freelist == root))
    {
        return Err(unverified(data));
    }
    Ok(page)
}

// The length's high byte encodes alignment padding. Only fixed-size
// startup records are inspected, never user entries or an entire WAL.
fn record(file: &mut fs::File, kind: u8, data: &Path) -> Result<()> {
    let mut header = [0_u8; 8];
    file.read_exact(&mut header).map_err(|_| unverified(data))?;
    let flag = std::mem::take(&mut header[7]);
    let size = u64::from_le_bytes(header);
    let mut bytes = [0_u8; 64];
    if !(4..=bytes.len() as u64).contains(&size) {
        return Err(unverified(data));
    }
    let size = size as usize;
    let padded = size.next_multiple_of(8);
    let pad = padded - size;
    if flag != if pad == 0 { 0 } else { 0x80 | pad as u8 } {
        return Err(unverified(data));
    }
    file.read_exact(&mut bytes[..padded])
        .map_err(|_| unverified(data))?;
    let end = bytes[3..size]
        .iter()
        .take(5)
        .position(|b| b & 0x80 == 0)
        .map(|i| 4 + i)
        .ok_or_else(|| unverified(data))?;
    if bytes[..3] != [8, kind, 16]
        || bytes[size..padded].iter().any(|&b| b != 0)
        || (kind == 4 && end != size)
        || (kind != 4
            && (end + 2 >= size
                || bytes[end] != 26
                || usize::from(bytes[end + 1]) != size - end - 2))
    {
        return Err(unverified(data));
    }
    Ok(())
}
