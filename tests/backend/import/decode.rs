use finance_lib::import::decode::decode;

#[test]
fn decodes_utf8_and_drops_the_byte_order_mark() {
    assert_eq!(decode("\u{feff}Łódź".as_bytes()), "Łódź");
}

#[test]
fn falls_back_to_windows_1250() {
    let bytes = [0x42, 0x61, 0x6E, 0x6B, 0x6F, 0x77, 0x6F, 0x9C, 0xE6];
    assert_eq!(decode(&bytes), "Bankowość");
}
