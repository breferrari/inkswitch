//! Writes the list of an install, an addition, an update or a removal to files, for the scripts in `tests/emulator`. It
//! opens no port and knows no reader.
//!
//! `list_writes install <profile folder> <folder for the writes> <flash> <loader> <menu app> <name>...`
//! `list_writes remove <profile folder> <folder for the writes> <flash> <flash before the install> <slot to keep, 0 or 1>`
//! `list_writes add <profile folder> <folder for the writes> <flash> <image> <name> [<slot, 0 or 1>]`
//! `list_writes update <profile folder> <folder for the writes> <flash> <loader> <menu app>`
use std::error::Error;
use std::fmt::Write as _;
use std::{env, fs, path::Path};

use inkswitch_core::add::{self, Released};
use inkswitch_core::backup::{CheckedBackup, Description, Hashes};
use inkswitch_core::install::{self, Built};
use inkswitch_core::{inside, remove, update, Profile, Revisions};

/// The flash is made and not read, so it stands for the backup and for the reader.
fn backup(profile: &Profile, flash: Vec<u8>) -> Result<CheckedBackup, Box<dyn Error>> {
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
    Ok(CheckedBackup::new(&description, flash).map_err(|fault| fault.to_string())?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [what, profile, out, flash, rest @ ..] = args.as_slice() else {
        return Err("see the head of this file".into());
    };
    let read = |file: &str| fs::read_to_string(Path::new(profile).join(file));
    let profile = Profile::parse(&read("reader.toml")?, &read("partitions.csv")?)?;
    let flash = fs::read(flash)?;
    let steps = match (what.as_str(), rest) {
        ("install", [loader, menu, names @ ..]) => {
            let reader = inside(std::slice::from_ref(&profile), &profile.chip, flash.clone());
            let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
            install::plan(&profile, &reader, &backup(&profile, flash)?, &built, names)?.steps
        }
        ("remove", [sold, keep]) => {
            let sold = backup(&profile, fs::read(sold)?)?;
            remove::plan(&profile, &backup(&profile, flash)?, &sold, keep.parse()?, "")?.steps
        }
        ("add", [image, name, slot @ ..]) => {
            let released = Released::new(&profile, Revisions::new("v0.2", [0; 3]), &fs::read(image)?)?;
            let slot = slot.first().map(|s| s.parse()).transpose()?;
            add::plan(&profile, &backup(&profile, flash)?, &released, name, slot, "")?.steps
        }
        ("update", [loader, menu]) => {
            let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
            update::plan(&profile, &backup(&profile, flash)?, &built)?.steps
        }
        _ => return Err("see the head of this file".into()),
    };
    let mut list = String::new();
    for (i, write) in steps.writes("yes").unwrap_or_default().iter().enumerate() {
        fs::write(Path::new(out).join(format!("{i}.bin")), &write.bytes)?;
        writeln!(list, "{i} {:#x} {:?}", write.offset, write.part)?;
    }
    fs::write(Path::new(out).join("list.txt"), list)?;
    Ok(())
}
