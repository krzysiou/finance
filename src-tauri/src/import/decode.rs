use encoding_rs::WINDOWS_1250;

/// Decodes a statement file. mBank exports Windows-1250, Pekao exports UTF-8;
/// UTF-8 is tried first, a byte order mark is dropped.
pub fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => WINDOWS_1250.decode(bytes).0.into_owned(),
    }
}
