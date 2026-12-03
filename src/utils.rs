/// replace a single byte in a string
pub fn replace_byte(text: &mut String, byte_offset: usize, replacement: char) -> Option<()> {
    let old = text.get(byte_offset..)?.chars().next()?;
    let end = byte_offset + old.len_utf8();
    text.replace_range(byte_offset..end, &replacement.to_string());
    Some(())
}
