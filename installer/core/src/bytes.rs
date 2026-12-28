/// `N` bytes at `at`, or `None` if they are not all there.
pub(crate) fn array<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

pub(crate) fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    array(bytes, at).map(u16::from_le_bytes)
}

pub(crate) fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    array(bytes, at).map(u32::from_le_bytes)
}

/// `bytes` with erased flash behind them, up to a multiple of `size`.
pub(crate) fn padded(mut bytes: Vec<u8>, size: usize) -> Vec<u8> {
    bytes.resize(bytes.len().next_multiple_of(size), 0xFF);
    bytes
}

/// The text of a fixed field, up to its closing zero if it has one.
/// Control characters are replaced, because the text comes from outside and is shown in a terminal.
pub(crate) fn text(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    let shown = String::from_utf8_lossy(field.get(..end).unwrap_or_default());
    shown.chars().map(|c| if c.is_control() { '\u{FFFD}' } else { c }).collect()
}
