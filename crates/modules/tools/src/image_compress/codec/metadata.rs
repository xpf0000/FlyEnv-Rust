use super::{enabled, problem, reader};
use flyenv_shared::Result;
use image::ImageDecoder;
use serde_json::Value;

#[derive(Default)]
pub(super) struct Metadata {
    pub exif: Option<Vec<u8>>,
    pub icc: Option<Vec<u8>>,
}

impl Metadata {
    pub fn read(source: &[u8], config: &Value) -> Result<Self> {
        let keep = enabled(config, "withMetadata");
        let profile = enabled(config, "withIccProfile") || config["withIccProfile"] == "srgb";
        let mut meta = Self::default();
        if (keep || profile) && !source.is_empty() && super::super::heif_format(source).is_none() {
            let mut decoder = reader(source)?.into_decoder().map_err(problem)?;
            if keep {
                meta.exif = decoder.exif_metadata().map_err(problem)?;
            }
            meta.icc = decoder.icc_profile().map_err(problem)?;
        }
        if profile && meta.icc.is_none() {
            meta.icc = Some(lcms2::Profile::new_srgb().icc().map_err(problem)?);
        }
        Ok(meta)
    }

    pub fn webp(self, data: &mut Vec<u8>, width: u32, height: u32, alpha: bool) -> Result<()> {
        if self.icc.is_none() && self.exif.is_none() {
            return Ok(());
        }
        fn chunk(dst: &mut Vec<u8>, id: &[u8; 4], bytes: &[u8]) {
            dst.extend(id);
            dst.extend((bytes.len() as u32).to_le_bytes());
            dst.extend(bytes);
            if bytes.len() % 2 == 1 {
                dst.push(0)
            }
        }
        if data.len() < 20 || &data[..4] != b"RIFF" {
            return Err(problem("Invalid WebP stream"));
        }
        let flags = u8::from(self.icc.is_some()) * 32 + u8::from(self.exif.is_some()) * 8;
        let mut output = data[..12].to_vec();
        let offset = if &data[12..16] == b"VP8X" {
            if data.len() < 30 {
                return Err(problem("Invalid WebP header"));
            }
            output.extend(&data[12..30]);
            output[20] |= flags;
            30
        } else {
            let mut header = vec![flags | (u8::from(alpha) << 4), 0, 0, 0];
            header.extend(&(width - 1).to_le_bytes()[..3]);
            header.extend(&(height - 1).to_le_bytes()[..3]);
            chunk(&mut output, b"VP8X", &header);
            12
        };
        if let Some(icc) = self.icc {
            chunk(&mut output, b"ICCP", &icc)
        }
        output.extend(&data[offset..]);
        if let Some(exif) = self.exif {
            chunk(&mut output, b"EXIF", &exif)
        }
        let len = (output.len() - 8) as u32;
        output[4..8].copy_from_slice(&len.to_le_bytes());
        *data = output;
        Ok(())
    }
}

// RGB-only encoders require conversion back to display RGB after gamut mapping.
#[cfg(target_os = "macos")]
pub(super) fn map_space(image: image::DynamicImage, space: &Value) -> Result<image::DynamicImage> {
    use lcms2::{Intent, PixelFormat, Profile, Transform};
    let (name, format) = match space.as_str() {
        Some("cmyk") => ("Generic CMYK Profile.icc", PixelFormat::CMYK_8),
        Some("lab") => ("Generic Lab Profile.icc", PixelFormat::Lab_8),
        Some("rgb") => ("Generic RGB Profile.icc", PixelFormat::RGB_8),
        _ => return Ok(image),
    };
    let profile =
        Profile::new_file(std::path::Path::new("/System/Library/ColorSync/Profiles").join(name))?;
    let srgb = Profile::new_srgb();
    let to: Transform<u8, u8> = Transform::new(
        &srgb,
        PixelFormat::RGB_8,
        &profile,
        format,
        Intent::Perceptual,
    )
    .map_err(problem)?;
    let from: Transform<u8, u8> = Transform::new(
        &profile,
        format,
        &srgb,
        PixelFormat::RGB_8,
        Intent::Perceptual,
    )
    .map_err(problem)?;
    let mut rgba = image.into_rgba8();
    let width = rgba.width() as usize;
    let mut intermediate = vec![0u8; width * if space == "cmyk" { 4 } else { 3 }];
    let mut row = Vec::with_capacity(rgba.width() as usize * 3);
    for pixels in rgba.as_mut().chunks_exact_mut(width * 4) {
        row.clear();
        for p in pixels.as_chunks::<4>().0 {
            row.extend_from_slice(&p[..3]);
        }
        to.transform_pixels(&row, &mut intermediate);
        from.transform_pixels(&intermediate, &mut row);
        for (dst, src) in pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(row.as_chunks::<3>().0)
        {
            dst[..3].copy_from_slice(src);
        }
    }
    Ok(image::DynamicImage::ImageRgba8(rgba))
}
