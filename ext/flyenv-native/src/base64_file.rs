use base64::{Engine, engine::general_purpose::STANDARD};
use std::{fs::File, io::Read, path::Path};

// Match FileReader.readAsDataURL for binary files, including empty files.
pub fn encode(path: &Path) -> std::io::Result<String> {
    if !path.is_absolute() || !path.metadata()?.is_file() {
        return Err(std::io::Error::other("Choose a regular file"));
    }
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let mut url = format!("data:{mime};base64,");
    STANDARD.encode_string(bytes, &mut url);
    Ok(url)
}

pub fn decode(payload: &str) -> Result<Vec<u8>, base64::DecodeError> {
    STANDARD.decode(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_file_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("测试 #.unknownextension");
        assert!(encode(dir.path()).is_err());
        assert!(encode(&path).is_err());
        std::fs::write(&path, [0, 255, 254, 128]).unwrap();
        let url = encode(&path).unwrap();
        assert_eq!(url, "data:application/octet-stream;base64,AP/+gA==");
        assert_eq!(decode("AP/+gA==").unwrap(), [0, 255, 254, 128]);
        assert!(decode("AB==").is_err());
        assert!(decode("AA").is_err());
        let empty = dir.path().join("empty.PNG");
        std::fs::write(&empty, []).unwrap();
        assert_eq!(encode(&empty).unwrap(), "data:image/png;base64,");
        assert!(decode("").unwrap().is_empty());
    }
}
