//! Bounded primitives shared by the LevelDB and IndexedDB readers.
use super::{Result, invalid};

pub(super) struct Bytes<'a>(pub &'a [u8]);
impl<'a> Bytes<'a> {
    pub fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (prefix, rest) = self.0.split_at_checked(len).ok_or_else(invalid)?;
        self.0 = rest;
        Ok(prefix)
    }
    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn number(&mut self, size: usize) -> Result<u64> {
        let mut bytes = [0; 8];
        bytes
            .get_mut(..size)
            .ok_or_else(invalid)?
            .copy_from_slice(self.take(size)?);
        Ok(u64::from_le_bytes(bytes))
    }
    pub fn varint(&mut self) -> Result<u64> {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            if shift == 63 && byte > 1 {
                return Err(invalid());
            }
            value |= u64::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(value);
            }
        }
        Err(invalid())
    }
    pub fn size(&mut self) -> Result<usize> {
        self.varint()?.try_into().map_err(|_| invalid())
    }
    pub fn field(&mut self) -> Result<&'a [u8]> {
        let len = self.size()?;
        self.take(len)
    }
    pub fn done(&self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(invalid())
        }
    }
}

const CRC32C: [u32; 256] = {
    let mut table = [0; 256];
    let mut n = 0;
    while n < 256 {
        let mut crc = n as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 == 0 { 0 } else { 0x82f63b78 };
            bit += 1;
        }
        table[n] = crc;
        n += 1;
    }
    table
};

pub(super) fn checksum(data: &[u8], expected: u64) -> Result<()> {
    let mut crc = u32::MAX;
    for byte in data {
        crc = CRC32C[((crc as u8) ^ byte) as usize] ^ (crc >> 8);
    }
    if u64::from((!crc).rotate_right(15).wrapping_add(0xa282ead8)) != expected {
        return Err(invalid());
    }
    Ok(())
}

/// Raw Snappy blocks are used both by LevelDB tables and by Blink values.
/// Limit expansion before allocation, including overlapping short copies.
pub(super) fn uncompress(data: &[u8]) -> Result<Vec<u8>> {
    let mut input = Bytes(data);
    let size = input.size()?;
    if size > super::MAX_VALUE {
        return Err(invalid());
    }
    let mut out = Vec::new();
    while !input.0.is_empty() {
        let tag = usize::from(input.byte()?);
        let (len, offset) = match tag & 3 {
            0 => {
                let n = tag >> 2;
                let len = if n < 60 {
                    n
                } else {
                    input.number(n - 59)? as usize
                } + 1;
                if len > size - out.len() {
                    return Err(invalid());
                }
                out.extend_from_slice(input.take(len)?);
                continue;
            }
            1 => (
                4 + ((tag >> 2) & 7),
                ((tag & 224) << 3) | usize::from(input.byte()?),
            ),
            2 => (1 + (tag >> 2), input.number(2)? as usize),
            _ => (1 + (tag >> 2), input.number(4)? as usize),
        };
        if offset == 0 || offset > out.len() || len > size - out.len() {
            return Err(invalid());
        }
        for _ in 0..len {
            out.push(out[out.len() - offset]);
        }
    }
    if out.len() == size {
        Ok(out)
    } else {
        Err(invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compressed_records_are_bounded() -> Result<()> {
        assert_eq!(uncompress(&[8, 4, b'a', b'b', 22, 2, 0])?, b"abababab");
        for bytes in [
            &[1, 0][..],
            &[8, 0, 1, 2, 0, 0],
            &[3, 0, 1, 14, 1, 0],
            &[255; 12],
        ] {
            assert!(uncompress(bytes).is_err());
        }
        Ok(())
    }
}
