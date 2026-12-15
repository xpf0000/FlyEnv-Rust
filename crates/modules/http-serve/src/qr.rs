use flyenv_shared::{Error, Result};
use qrcode::{Color, EcLevel, QrCode};

pub fn png(url: &str, pixels: u32) -> Result<Vec<u8>> {
    let code = QrCode::with_error_correction_level(url, EcLevel::M)
        .map_err(|error| Error::new("qr", error))?;
    let modules = code.width() as u32;
    let margin = 1;
    let side = modules + 2 * margin;
    let mut pixels_gray = vec![255; pixels as usize * pixels as usize];
    for y in 0..pixels {
        for x in 0..pixels {
            let column = x * side / pixels;
            let row = y * side / pixels;
            if (margin..modules + margin).contains(&column)
                && (margin..modules + margin).contains(&row)
                && code[((column - margin) as usize, (row - margin) as usize)] == Color::Dark
            {
                pixels_gray[(y * pixels + x) as usize] = 0;
            }
        }
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, pixels, pixels);
    encoder.set_color(png::ColorType::Grayscale);
    {
        let mut output = encoder
            .write_header()
            .map_err(|error| Error::new("qr", error))?;
        output
            .write_image_data(&pixels_gray)
            .map_err(|error| Error::new("qr", error))?;
    }
    Ok(bytes)
}
