use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result};
use qrcode::{
    Color, EcLevel, QrCode, Version,
    bits::Bits,
    optimize::{Optimizer, Parser, total_encoded_len},
    types::{Mode, QrError, QrResult},
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Low,
    Medium,
    Quartile,
    High,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    text: String,
    foreground: String,
    background: String,
    level: Level,
}

// The automatic parser assumes Shift-JIS for some byte pairs. Our input is UTF-8.
// Keep numeric/alphanumeric compression, but never reinterpret UTF-8 as Kanji.
fn encode(data: &[u8], level: EcLevel) -> QrResult<QrCode> {
    if data.is_empty() || data.len() > 7089 {
        return Err(QrError::DataTooLong);
    }
    let segments = || {
        Parser::new(data).map(|mut segment| {
            if segment.mode == Mode::Kanji {
                segment.mode = Mode::Byte;
            }
            segment
        })
    };
    for (start, end) in [(1, 9), (10, 26), (27, 40)] {
        let version = Version::Normal(end);
        let optimized = Optimizer::new(segments(), version).collect::<Vec<_>>();
        let length = total_encoded_len(&optimized, version);
        for number in start..=end {
            let mut bits = Bits::new(Version::Normal(number));
            if length <= bits.max_len(level)? {
                bits.push_segments(data, optimized.into_iter())?;
                bits.push_terminator(level)?;
                return QrCode::with_bits(bits, level);
            }
        }
    }
    Err(QrError::DataTooLong)
}

fn rgba(value: &str) -> Result<[u8; 4]> {
    value
        .parse::<csscolorparser::Color>()
        .map(|c| c.to_rgba8())
        .map_err(|e| Error::new("qr", e))
}

pub(super) fn generate(input: Input) -> Result<String> {
    let level = match input.level {
        Level::Low => EcLevel::L,
        Level::Medium => EcLevel::M,
        Level::Quartile => EcLevel::Q,
        Level::High => EcLevel::H,
    };
    let code = encode(input.text.trim().as_bytes(), level).map_err(|e| Error::new("qr", e))?;
    let dark = rgba(&input.foreground)?;
    let light = rgba(&input.background)?;
    const SIDE: usize = 1024;
    const MARGIN: usize = 4;
    let width = code.width();
    let module = |pixel| pixel * (width + 2 * MARGIN) / SIDE;
    // One bit per pixel, with the two exact RGBA values in the palette.
    let mut pixels = vec![0u8; SIDE * SIDE / 8];
    for (y, row) in pixels
        .as_chunks_mut::<{ SIDE / 8 }>()
        .0
        .iter_mut()
        .enumerate()
    {
        let j = module(y);
        if !(MARGIN..width + MARGIN).contains(&j) {
            continue;
        }
        for x in 0..SIDE {
            let i = module(x);
            if (MARGIN..width + MARGIN).contains(&i)
                && code[(i - MARGIN, j - MARGIN)] == Color::Dark
            {
                row[x / 8] |= 128 >> (x % 8);
            }
        }
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, SIDE as u32, SIDE as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::One);
    encoder.set_palette([&light[..3], &dark[..3]].concat());
    encoder.set_trns(vec![light[3], dark[3]]);
    {
        let mut writer = encoder.write_header().map_err(|e| Error::new("qr", e))?;
        writer
            .write_image_data(&pixels)
            .map_err(|e| Error::new("qr", e))?;
        writer.finish().map_err(|e| Error::new("qr", e))?;
    }
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_capacity_and_invalid_inputs() {
        for (level, limit) in [
            (EcLevel::L, 2953),
            (EcLevel::M, 2331),
            (EcLevel::Q, 1663),
            (EcLevel::H, 1273),
        ] {
            assert!(encode(&vec![b'a'; limit], level).is_ok());
            assert!(encode(&vec![b'a'; limit + 1], level).is_err());
        }
        assert!(encode(&[b'1'; 7089], EcLevel::L).is_ok());
        assert!(encode(&[b'1'; 7090], EcLevel::L).is_err());
        assert!(encode(b"", EcLevel::L).is_err());
        assert!(rgba("bad color").is_err());
        assert_eq!(rgba("#12345680").unwrap(), [18, 52, 86, 128]);
    }

    #[test]
    fn qr_palette_and_quiet_zone_match_the_preview() {
        let image = generate(Input {
            text: "  https://flyenv.com  ".into(),
            foreground: "#12345680".into(),
            background: "#abcdef40".into(),
            level: Level::Medium,
        })
        .unwrap();
        let data = STANDARD
            .decode(image.strip_prefix("data:image/png;base64,").unwrap())
            .unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(data))
            .read_info()
            .unwrap();
        assert_eq!(
            reader.info().palette.as_deref().unwrap(),
            &[171, 205, 239, 18, 52, 86]
        );
        assert_eq!(reader.info().trns.as_deref().unwrap(), &[64, 128]);
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut buffer).unwrap();
        assert_eq!((frame.width, frame.height), (1024, 1024));
        // Version 2 (25 modules), with 4 modules of margin on each side.
        let start = (4_usize * 1024).div_ceil(33);
        let bit = |x: usize, y: usize| buffer[y * 128 + x / 8] & (128 >> (x % 8));
        assert_ne!(bit(start, start), 0);
        for i in 0..1024 {
            assert_eq!(bit(start - 1, i) | bit(i, start - 1), 0);
            assert_eq!(bit(1024 - start + 1, i) | bit(i, 1024 - start + 1), 0);
        }
    }
}
