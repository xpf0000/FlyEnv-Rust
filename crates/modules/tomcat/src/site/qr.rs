use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use qrcode::{Color, QrCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    id: u64,
    revision: String,
    export: bool,
}

pub(super) fn render(module: &TomcatModule, args: Request) -> Result<String> {
    let snapshot = module.registry()?.read()?;
    let site = snapshot
        .items
        .iter()
        .find(|s| s.id == args.id && snapshot.revision == args.revision)
        .ok_or_else(|| invalid("Tomcat site changed"))?;
    let tls = site.use_ssl
        && !site.ssl.cert.as_os_str().is_empty()
        && !site.ssl.key.as_os_str().is_empty();
    let (scheme, port, default) = if tls {
        ("https", site.port.tomcat_ssl, 443)
    } else {
        ("http", site.port.tomcat, 80)
    };
    let mut url = format!("{scheme}://{}", site.name.trim());
    if port != default {
        url.push_str(&format!(":{port}"));
    }
    let qr = QrCode::new(url.as_bytes()).map_err(|e| Error::new("qr", e))?;
    let size = if args.export { 300 } else { 240 };
    let side = qr.width() + 2;
    let mut gray = vec![255; size * size];
    for (i, pixel) in gray.iter_mut().enumerate() {
        let x = (i % size) * side / size;
        let y = (i / size) * side / size;
        if (1..side - 1).contains(&x)
            && (1..side - 1).contains(&y)
            && qr[(x - 1, y - 1)] == Color::Dark
        {
            *pixel = 0;
        }
    }
    let mut bytes = Vec::new();
    let mut png = png::Encoder::new(&mut bytes, size as u32, size as u32);
    png.set_color(png::ColorType::Grayscale);
    png.write_header()
        .and_then(|mut w| w.write_image_data(&gray))
        .map_err(|e| Error::new("qr", e))?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}
