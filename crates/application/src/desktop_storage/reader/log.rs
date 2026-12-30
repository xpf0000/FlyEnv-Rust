//! Read only the live set described by LevelDB's CURRENT manifest. Replay
//! complete WriteBatches, retaining sequence numbers and deletion markers.
use super::{
    Catalog, Files, Result,
    bytes::{Bytes, checksum},
    invalid, table,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Manifest {
    log: Option<u64>,
    next: Option<u64>,
    sequence: Option<u64>,
    previous: u64,
    tables: BTreeMap<u64, usize>,
    comparator_checked: bool,
}

impl Manifest {
    fn apply(&mut self, record: &[u8], comparator: &[u8]) -> Result<()> {
        let mut input = Bytes(record);
        while !input.0.is_empty() {
            match input.varint()? {
                1 => {
                    if input.field()? != comparator {
                        return Err(invalid());
                    }
                    self.comparator_checked = true;
                }
                2 => self.log = Some(input.varint()?),
                3 => self.next = Some(input.varint()?),
                4 => self.sequence = Some(input.varint()?),
                5 => {
                    input.varint()?;
                    input.field()?;
                }
                6 => {
                    input.varint()?;
                    self.tables.remove(&input.varint()?);
                }
                7 => {
                    input.varint()?;
                    let number = input.varint()?;
                    let size = input.size()?;
                    input.field()?;
                    input.field()?;
                    self.tables.insert(number, size);
                }
                9 => self.previous = input.varint()?,
                _ => return Err(invalid()),
            }
        }
        Ok(())
    }
}

pub(super) fn open(files: &Files<'_>, store: super::Store) -> Result<Catalog> {
    let current = files.read("CURRENT")?;
    let name = std::str::from_utf8(&current)
        .ok()
        .and_then(|s| s.strip_suffix('\n'))
        .ok_or_else(invalid)?;
    if !name
        .strip_prefix("MANIFEST-")
        .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(invalid());
    }
    let mut manifest = Manifest::default();
    let comparator: &[u8] = if store == super::Store::Indexed {
        b"idb_cmp1"
    } else {
        b"leveldb.BytewiseComparator"
    };
    records(&files.read(name)?, |row| manifest.apply(row, comparator))?;
    // A snapshot at the start of a new MANIFEST is not a commit by
    // itself. VersionSet::Recover requires all three metadata fields.
    let log = manifest.log.ok_or_else(invalid)?;
    if !manifest.comparator_checked || manifest.next.is_none() || manifest.sequence.is_none() {
        return Err(invalid());
    }
    let mut catalog = Catalog::new(store);
    let mut total = 0u64;
    let mut live_file = |name: &str| -> Result<Vec<u8>> {
        let declared = files.entries.get(name).ok_or_else(invalid)?.len;
        total = total
            .checked_add(declared)
            .filter(|n| *n <= super::MAX_STORE)
            .ok_or_else(invalid)?;
        files.read(name)
    };
    for (id, expected) in manifest.tables {
        let mut name = format!("{id:06}.ldb");
        if !files.entries.contains_key(&name) {
            name = format!("{id:06}.sst");
        }
        let data = live_file(&name)?;
        if data.len() != expected {
            return Err(invalid());
        }
        table::visit(&data, &mut catalog)?;
    }
    let mut found = log == 0;
    for name in files.entries.keys() {
        let Some(id) = name
            .strip_suffix(".log")
            .and_then(|n| n.parse::<u64>().ok())
        else {
            continue;
        };
        if id >= log || id == manifest.previous {
            found |= id == log;
            records(&live_file(name)?, |row| batch(row, &mut catalog))?;
        }
    }
    if !found {
        return Err(invalid());
    }
    Ok(catalog)
}

fn records(file: &[u8], mut emit: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
    let mut partial: Option<Vec<u8>> = None;
    for block in file.chunks(32768) {
        let mut input = Bytes(block);
        while input.0.len() >= 7 {
            let crc = input.number(4)?;
            let length = input.number(2)? as usize;
            let data = input.take(length + 1)?;
            let (kind, body) = data.split_first().ok_or_else(invalid)?;
            if *kind == 0 && length == 0 && crc == 0 && input.0.iter().all(|b| *b == 0) {
                break;
            }
            checksum(data, crc)?;
            match (*kind, &mut partial) {
                (1, None) => emit(body)?,
                (2, None) => partial = Some(body.to_vec()),
                (3 | 4, Some(row)) => {
                    row.extend_from_slice(body);
                    if *kind == 4 {
                        emit(row)?;
                        partial = None;
                    }
                }
                _ => return Err(invalid()),
            }
        }
        if input.0.iter().any(|b| *b != 0) {
            return Err(invalid());
        }
    }
    if partial.is_some() {
        return Err(invalid());
    }
    Ok(())
}

fn batch(record: &[u8], catalog: &mut Catalog) -> Result<()> {
    let mut input = Bytes(record);
    let first = input.number(8)?;
    let count = input.number(4)?;
    if first
        .checked_add(count.saturating_sub(1))
        .is_none_or(|last| last > u64::MAX >> 8)
    {
        return Err(invalid());
    }
    for i in 0..count {
        let op = input.byte()?;
        let key = input.field()?;
        let value = match op {
            0 => None,
            1 => Some(input.field()?),
            _ => return Err(invalid()),
        };
        catalog.record(first.checked_add(i).ok_or_else(invalid)?, key, value)?;
    }
    input.done()
}
