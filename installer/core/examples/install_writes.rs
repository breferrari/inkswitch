//! Writes the list of an install to files, for `tests/emulator/install.py`. It opens no port and knows no reader.
//!
//! `install_writes <profile folder> <flash> <loader> <menu app> <folder for the writes> <name>...`
use std::error::Error;
use std::fmt::Write as _;
use std::{env, fs, path::Path};

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::install::{plan, Built, CheckedBackup};
use inkswitch_core::{inside, Profile};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [profile, flash, loader, menu, out, names @ ..] = args.as_slice() else {
        return Err("see the head of this file".into());
    };
    let read = |file: &str| fs::read_to_string(Path::new(profile).join(file));
    let profile = Profile::parse(&read("reader.toml")?, &read("partitions.csv")?)?;
    let flash = fs::read(flash)?;
    // The flash is made and not read, so it stands for the backup and for the reader.
    let reader = inside(std::slice::from_ref(&profile), &profile.chip, flash.clone());
    let none = String::new;
    let description = Description {
        model: profile.model.clone(),
        chip: profile.chip.clone(),
        revision: none(),
        mac: none(),
        date: none(),
        esptool: none(),
        hashes: Hashes::of(&flash),
    };
    let backup = CheckedBackup::new(&description, flash).map_err(|fault| fault.to_string())?;
    let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
    let plan = plan(&profile, &reader, &backup, &built, names)?;
    let mut list = String::new();
    for (i, write) in plan.writes("yes").unwrap_or_default().iter().enumerate() {
        fs::write(Path::new(out).join(format!("{i}.bin")), &write.bytes)?;
        writeln!(list, "{i} {:#x} {:?}", write.offset, write.part)?;
    }
    fs::write(Path::new(out).join("list.txt"), list)?;
    Ok(())
}
