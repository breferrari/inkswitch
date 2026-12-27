//! The installer's command line. The commands are in `specs/001-boot-menu/contracts/installer-cli.md`.

use std::process::ExitCode;

/// What the program says until it has commands.
const NOT_YET: &str = "inkswitch: no command is built yet";

fn main() -> ExitCode {
    eprintln!("{NOT_YET}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    #[test]
    fn uses_the_core() {
        assert_eq!(inkswitch_core::crc32(b"123456789"), 0xCBF4_3926);
    }
}
