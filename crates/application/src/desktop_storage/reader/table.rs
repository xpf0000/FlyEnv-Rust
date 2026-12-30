//! Read LevelDB tables through their index blocks. Never seek by a lexicographic
//! comparison: Chromium orders the keys with its own IndexedDB comparator.
use super::{
    Catalog, Result,
    bytes::{Bytes, checksum, uncompress},
    invalid,
};
use std::borrow::Cow;

pub(super) fn visit(data: &[u8], catalog: &mut Catalog) -> Result<()> {
    let (body, footer) = data
        .split_at_checked(data.len().checked_sub(48).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    if !footer.ends_with(&0xdb4775248b80fb57u64.to_le_bytes()) {
        return Err(invalid());
    }
    let mut footer = Bytes(&footer[..40]);
    footer.varint()?;
    footer.varint()?;
    let index = block(body, &mut footer)?;
    let mut end = 0;
    entries(&index, |_, handle| {
        let mut position = Bytes(handle);
        let offset = position.size()?;
        let length = position.size()?;
        position.done()?;
        if offset < end {
            return Err(invalid());
        }
        let bytes = block(body, &mut Bytes(handle))?;
        end = offset + length + 5;
        entries(&bytes, |key, value| {
            let split = key.len().checked_sub(8).ok_or_else(invalid)?;
            let (key, sequence) = key.split_at(split);
            let tag = Bytes(sequence).number(8)?;
            let value = match tag & 255 {
                0 => None,
                1 => Some(value),
                _ => return Err(invalid()),
            };
            catalog.record(tag >> 8, key, value)
        })
    })
}

fn block<'a>(body: &'a [u8], handle: &mut Bytes<'_>) -> Result<Cow<'a, [u8]>> {
    let offset = handle.size()?;
    let len = handle.size()?;
    let mut input = Bytes(body.get(offset..).ok_or_else(invalid)?);
    let data = input.take(len.checked_add(1).ok_or_else(invalid)?)?;
    checksum(data, input.number(4)?)?;
    match data[len] {
        0 => Ok(Cow::Borrowed(&data[..len])),
        1 => Ok(Cow::Owned(uncompress(&data[..len])?)),
        _ => Err(invalid()),
    }
}

fn entries(data: &[u8], mut emit: impl FnMut(&[u8], &[u8]) -> Result<()>) -> Result<()> {
    let end = data.len().checked_sub(4).ok_or_else(invalid)?;
    let count = Bytes(&data[end..]).number(4)? as usize;
    if count == 0 || count > end / 4 {
        return Err(invalid());
    }
    let boundary = end - 4 * count;
    let mut input = Bytes(&data[..boundary]);
    let mut restarts = Bytes(&data[boundary..end]);
    let mut next = Some(restarts.number(4)? as usize);
    if next != Some(0) {
        return Err(invalid());
    }
    let mut key = Vec::new();
    while !input.0.is_empty() {
        let position = boundary - input.0.len();
        let prefix = input.size()?;
        if let Some(offset) = next {
            if offset < position || offset >= boundary {
                return Err(invalid());
            }
            if offset == position {
                if prefix != 0 {
                    return Err(invalid());
                }
                next = if restarts.0.is_empty() {
                    None
                } else {
                    Some(restarts.number(4)? as usize)
                };
            }
        }
        let extra = input.size()?;
        let len = input.size()?;
        if prefix > key.len() || extra > super::MAX_VALUE.saturating_sub(prefix) {
            return Err(invalid());
        }
        key.truncate(prefix);
        key.extend_from_slice(input.take(extra)?);
        emit(&key, input.take(len)?)?;
    }
    if !restarts.0.is_empty() || (next.is_some() && boundary != 0) {
        return Err(invalid());
    }
    Ok(())
}
