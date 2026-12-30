//! Match Chromium's database and object store metadata by name. File values
//! with identical application keys in other stores or origins are unrelated.
use super::super::keys;
use super::{Items, Result, Stamp, Store, bytes::Bytes, invalid, read_file, value};
use std::{collections::BTreeMap, path::Path};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Database(String),
    Store(u64, u64),
    Item(u64, u64, String),
    Blob(u64, u64, String),
    Local(String),
}

fn string(input: &mut Bytes<'_>) -> Result<String> {
    let len = input.size()?.checked_mul(2).ok_or_else(invalid)?;
    utf16(input.take(len)?, u16::from_be_bytes)
}
fn utf16(raw: &[u8], word: fn([u8; 2]) -> u16) -> Result<String> {
    if !raw.len().is_multiple_of(2) {
        return Err(invalid());
    }
    let words = raw.as_chunks::<2>().0.iter().copied().map(word);
    char::decode_utf16(words)
        .collect::<std::result::Result<String, _>>()
        .map_err(|_| invalid())
}
fn local_string(raw: &[u8]) -> Result<String> {
    match raw.split_first() {
        Some((0, rest)) => utf16(rest, u16::from_le_bytes),
        Some((1, rest)) => Ok(rest.iter().copied().map(char::from).collect()),
        _ => Err(invalid()),
    }
}
fn local_key(raw: &[u8]) -> Result<Option<Key>> {
    let Some(suffix) = raw.strip_prefix(b"_file://\0") else {
        return Ok(None);
    };
    if suffix.len() > 720 {
        return Ok(None);
    }
    let key = local_string(suffix)?;
    Ok(keys::local(&key).is_some().then_some(Key::Local(key)))
}
fn indexed_key(raw: &[u8]) -> Result<Option<Key>> {
    let mut input = Bytes(raw);
    let lengths = usize::from(input.byte()?);
    let db = input.number(1 + (lengths >> 5))?;
    let store = input.number(1 + ((lengths >> 2) & 7))?;
    let index = input.number(1 + (lengths & 3))?;
    if input.0.is_empty() {
        return Ok(None);
    }
    let kind = input.byte()?;
    match (db, store, index, kind) {
        (0, 0, 0, 201) => {
            let origin = string(&mut input)?;
            let name = string(&mut input)?;
            Ok((matches!(origin.as_str(), "file__0@1" | "file__0")
                && name == "localforage"
                && input.0.is_empty())
            .then_some(Key::Database(origin)))
        }
        (db, 0, 0, 50) if db > 0 => {
            let id = input.varint()?;
            Ok((input.0 == [0]).then_some(Key::Store(db, id)))
        }
        (db, st, 1 | 3, 1) if db > 0 && st > 0 && input.0.len() <= 640 => {
            let key = string(&mut input)?;
            if !input.0.is_empty() || keys::indexed(&key).is_none() {
                return Ok(None);
            }
            Ok(Some(if index == 1 {
                Key::Item(db, st, key)
            } else {
                Key::Blob(db, st, key)
            }))
        }
        _ => Ok(None),
    }
}

struct Row {
    sequence: u64,
    value: Option<Vec<u8>>,
}
#[derive(Default)]
pub(super) struct Catalog {
    source: Store,
    rows: BTreeMap<Key, Row>,
    size: usize,
}
impl Catalog {
    pub fn new(source: Store) -> Self {
        Self {
            source,
            ..Default::default()
        }
    }
    pub fn record(&mut self, sequence: u64, key: &[u8], value: Option<&[u8]>) -> Result<()> {
        let parsed = if self.source == Store::Indexed {
            indexed_key(key)?
        } else {
            local_key(key)?
        };
        let Some(key) = parsed else { return Ok(()) };
        if let Some(row) = self.rows.get(&key) {
            if row.sequence >= sequence {
                return Ok(());
            }
            self.size -= row.value.as_ref().map_or(0, Vec::len);
        }
        let len = value.map_or(0, <[u8]>::len);
        self.size += len;
        if len > super::MAX_VALUE || self.size > super::MAX_VALUE * 4 || self.rows.len() > 4096 {
            return Err(invalid());
        }
        self.rows.insert(
            key,
            Row {
                sequence,
                value: value.map(<[u8]>::to_vec),
            },
        );
        Ok(())
    }

    fn store(&self) -> Result<Option<(u64, u64)>> {
        // Origin encodings have independent deletion sequences. Never
        // resolve two live databases by the timing of their metadata writes.
        let mut database = None;
        for (key, row) in &self.rows {
            if let Key::Database(_) = key
                && let Some(raw) = row.value.as_deref()
            {
                let id = Bytes(raw).number(raw.len())?;
                if id == 0 || database.is_some_and(|old| old != id) {
                    return Err(invalid());
                }
                database = Some(id);
            }
        }
        let Some(database) = database else {
            return Ok(None);
        };
        let mut store = None;
        for (key, row) in &self.rows {
            let Key::Store(db, id) = key else { continue };
            let Some(value) = &row.value else { continue };
            if *db != database || utf16(value, u16::from_be_bytes)? != "keyvaluepairs" {
                continue;
            }
            if store.is_some() {
                return Err(invalid());
            }
            store = Some(*id);
        }
        Ok(store.map(|id| (database, id)))
    }

    pub fn values(&self, root: &Path) -> Result<Option<Items>> {
        let mut items = Items::new();
        let mut external = Vec::new();
        let mut budget = super::MAX_VALUE * 4;
        let selected = self.store()?;
        if self.source == Store::Indexed && selected.is_none() {
            return Ok(None);
        }
        for (key, row) in &self.rows {
            let Some(raw) = &row.value else { continue };
            match key {
                Key::Local(name) => {
                    items.insert(
                        name.clone(),
                        local_string(raw).map(serde_json::Value::String),
                    );
                }
                Key::Item(db, st, name) if selected == Some((*db, *st)) => {
                    let mut load = || {
                        let mut input = Bytes(raw);
                        input.varint()?; // Record version.
                        if let Some(wrapper) = input.0.strip_prefix(&[0xff, 17, 1]) {
                            let meta = self
                                .rows
                                .get(&Key::Blob(*db, *st, name.clone()))
                                .and_then(|r| r.value.as_deref())
                                .ok_or_else(invalid)?;
                            let (contents, path, stamp) = blob(root, *db, wrapper, meta)?;
                            external.push((path, stamp));
                            value::decode_bounded(&contents, &mut budget, name)
                        } else {
                            value::decode_bounded(input.0, &mut budget, name)
                        }
                    };
                    items.insert(name.clone(), load());
                }
                _ => {}
            }
        }
        for (path, stamp) in external {
            if Stamp::at(&path)? != stamp {
                return Err(super::busy());
            }
        }
        Ok(Some(items))
    }
}

/// Blink wraps a large serialized value in one external object. Accept only
/// that wrapper and its matching size, never arbitrary user files or URLs.
fn blob(
    root: &Path,
    db: u64,
    wrapper: &[u8],
    meta: &[u8],
) -> Result<(Vec<u8>, std::path::PathBuf, Stamp)> {
    let mut wrapper = Bytes(wrapper);
    let size = wrapper.size()?;
    if size > super::MAX_VALUE || wrapper.varint()? != 0 {
        return Err(invalid());
    }
    wrapper.done()?;
    let mut meta = Bytes(meta);
    if meta.byte()? != 0 {
        return Err(invalid());
    }
    let id = meta.varint()?;
    if string(&mut meta)? != "application/vnd.blink-idb-value-wrapper" || meta.size()? != size {
        return Err(invalid());
    }
    meta.done()?;
    let blobs = root.with_extension("blob");
    let path = blobs.join(format!("{db:x}/{:02x}/{id:x}", (id >> 8) & 255));
    let stamp = Stamp::at(&path)?;
    if stamp.len != size as u64 {
        return Err(invalid());
    }
    Ok((read_file(&blobs, &path, &stamp)?, path, stamp))
}

#[test]
fn origin_tombstones_are_scoped_before_resolving_a_database() -> Result<()> {
    fn string(out: &mut Vec<u8>, name: &str) {
        out.push(name.len() as u8);
        out.extend(name.encode_utf16().flat_map(u16::to_be_bytes));
    }
    fn database(origin: &str) -> Vec<u8> {
        let mut key = vec![0, 0, 0, 0, 201];
        string(&mut key, origin);
        string(&mut key, "localforage");
        key
    }
    let old = database("file__0");
    let current = database("file__0@1");
    let mut catalog = Catalog::new(Store::Indexed);
    let store = "keyvaluepairs"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect::<Vec<_>>();
    catalog.record(1, &old, Some(&[1]))?;
    catalog.record(2, &current, Some(&[2]))?;
    catalog.record(3, &[0, 2, 0, 0, 50, 1, 0], Some(&store))?;
    assert!(catalog.store().is_err());
    catalog.record(4, &old, None)?;
    assert_eq!(catalog.store()?, Some((2, 1)));
    assert!(catalog.values(Path::new("."))?.unwrap().is_empty());
    catalog.record(5, &current, None)?;
    assert!(catalog.values(Path::new("."))?.is_none());
    Ok(())
}
