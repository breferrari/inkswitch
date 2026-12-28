/// CRC-32 as the menu app computes it over its record: polynomial `0xEDB88320`,
/// initial value and final XOR `0xFFFFFFFF`.
#[must_use]
pub fn crc32(data: &[u8]) -> u32 {
    update(u32::MAX, data)
}

/// The same with the initial value 0, as ESP-IDF has it over an entry of otadata.
pub(crate) fn crc32_from_zero(data: &[u8]) -> u32 {
    update(0, data)
}

fn update(mut crc: u32, data: &[u8]) -> u32 {
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::crc32;

    #[test]
    fn matches_the_c_code() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }
}
