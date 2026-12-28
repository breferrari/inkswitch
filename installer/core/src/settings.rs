use std::fmt;

/// How the chip's ROM reads the flash, from the header of a loader's image. The ROM takes it from there at each start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    mode: u8,
    size_and_speed: u8,
}

impl Settings {
    pub(crate) fn of(image: &[u8]) -> Option<Self> {
        let [_, _, mode, size_and_speed] = *image.first_chunk()?;
        Some(Self { mode, size_and_speed })
    }

    /// The size of the flash, as far as the header can say it.
    pub(crate) fn flash_bytes(self) -> Option<u32> {
        (1u32 << 20).checked_shl(u32::from(self.size_and_speed >> 4)).filter(|bytes| *bytes > 0)
    }
}

/// The values are those of the ESP32-S3, from esptool 5.7.0, `targets/esp32s3.py` and `bin_image.py`.
impl fmt::Display for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.mode {
            0 => f.write_str("QIO")?,
            1 => f.write_str("QOUT")?,
            2 => f.write_str("DIO")?,
            3 => f.write_str("DOUT")?,
            other => write!(f, "mode {other}")?,
        }
        match self.size_and_speed & 0xF {
            0xF => f.write_str(", 80 MHz")?,
            0 => f.write_str(", 40 MHz")?,
            1 => f.write_str(", 26 MHz")?,
            2 => f.write_str(", 20 MHz")?,
            other => write!(f, ", speed {other}")?,
        }
        write!(f, ", {} MB", self.flash_bytes().unwrap_or(0) >> 20)
    }
}
