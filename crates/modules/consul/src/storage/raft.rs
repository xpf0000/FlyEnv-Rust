//! Structural bounds for original desktop stores. Only read the two Bolt
//! metadata pages and the first batch of each WAL. Consul owns full recovery.
use super::*;
use flyenv_core::desktop_store::open_file;
use std::io::{Seek, SeekFrom};

pub(super) fn verify(db: &Path) -> Result<()> {
    let mut file = open_file(db)?;
    let len = file.metadata()?.len();
    let page = meta(&mut file, 0, len)?;
    if meta(&mut file, page, len)? != page {
        return Err(ownership());
    }
    if db.ends_with("wal-meta.db") {
        for item in fs::read_dir(db.parent().ok_or_else(ownership)?)? {
            flyenv_platform::command::check_active()?;
            let path = item?.path();
            if path.extension().is_some_and(|s| s == "wal") {
                first_batch(&path)?;
            }
        }
    }
    Ok(())
}

// bbolt stores two alternating meta pages. Each page starts with a 16-byte
// page header. Its high-water mark is the first unallocated page number.
fn meta(file: &mut fs::File, start: u64, len: u64) -> Result<u64> {
    file.seek(SeekFrom::Start(start + 16))?;
    let mut buf = [0; 48];
    file.read_exact(&mut buf).map_err(|_| ownership())?;
    let size = u64::from(u32::from_le_bytes(
        buf[8..12].try_into().map_err(|_| ownership())?,
    ));
    let end = u64::from_le_bytes(buf[40..48].try_into().map_err(|_| ownership())?);
    if buf[..8] != [0xed, 0xda, 0x0c, 0xed, 2, 0, 0, 0]
        || !size.is_power_of_two()
        || size < 1024
        || end < 4
        || end > len / size
    {
        return Err(ownership());
    }
    Ok(size)
}

// raft-wal v0.4: 32-byte file header followed by 8-byte aligned frames.
// A preallocated file, header alone or cut entry is not a committed batch.
fn first_batch(path: &Path) -> Result<()> {
    let mut file = open_file(path)?;
    let size = file.metadata()?.len();
    let mut header = [0; 32];
    file.read_exact(&mut header).map_err(|_| ownership())?;
    if header[..4] != [0x0d, 0x6b, 0xeb, 0x58] {
        return Err(ownership());
    }
    let mut offset = 32;
    let mut entry = false;
    while offset + 8 <= size {
        flyenv_platform::command::check_active()?;
        let mut frame = [0; 8];
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut frame).map_err(|_| ownership())?;
        match frame[0] {
            1 => entry = true,
            2 if entry => (),
            3 if entry => return Ok(()),
            _ => return Err(ownership()),
        }
        let length = u32::from_le_bytes(frame[4..].try_into().map_err(|_| ownership())?);
        if length == 0 || length > 64 * 1024 * 1024 {
            return Err(ownership());
        }
        offset += 8 + u64::from(length).next_multiple_of(8);
    }
    Err(ownership())
}
