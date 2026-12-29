//! What an owner puts on the card for the boot menu. `common/include/isw_put_back.h` has the same rule.

/// The longest name of a file, without `.bin`.
const LONGEST: usize = 31;

/// The name of the file, in the folder `inkswitch` of the card, from which the menu writes this firmware back.
/// `None` if nothing of the firmware's name can be used.
pub fn file_name(firmware: &str) -> Option<String> {
    let mut name = String::new();
    let mut gap = false;
    for byte in firmware.bytes() {
        if !byte.is_ascii_alphanumeric() {
            gap = true;
            continue;
        }
        let dash = gap && !name.is_empty();
        if name.len() + usize::from(dash) + 1 > LONGEST {
            break;
        }
        if dash {
            name.push('-');
        }
        name.push(char::from(byte.to_ascii_lowercase()));
        gap = false;
    }
    (!name.is_empty()).then(|| name + ".bin")
}
