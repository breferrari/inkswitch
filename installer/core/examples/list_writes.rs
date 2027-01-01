//! Writes the list of an install, an addition, a set-up, an update or a removal to files, for the scripts in `tests/emulator`. It
//! opens no port and knows no reader. Beside each write is what the lead says that the reader does after a stop there.
//!
//! `list_writes install <profile folder> <folder for the writes> <flash> <loader> <menu app> <name>...`
//! `list_writes remove <profile folder> <folder for the writes> <flash> <flash before the install> <slot to keep, 0 or 1>`
//! `list_writes add <profile folder> <folder for the writes> <flash> <image> <name> [<slot, 0 or 1>]`
//! `list_writes update <profile folder> <folder for the writes> <flash> <loader> <menu app>`
//! `list_writes setup <profile folder> <folder for the writes> <flash> <loader> <menu app> <first> <its name> <second>
//! <its name> <slot to start, 0 or 1>`, where `<first>` is an image, or `keep`. It writes `anchors.txt` too: what the plan
//! says that starts after a cut in each write, or `Nothing 0`.
use std::error::Error;
use std::fmt::Write as _;
use std::{env, fs, path::Path};

use inkswitch_core::add::{self, Released};
use inkswitch_core::backup::{CheckedBackup, Description, Hashes};
use inkswitch_core::install::{self, Built};
use inkswitch_core::lead::{Answer, Ask, Job, Lead, Led, Look, Looked, State, Work};
use inkswitch_core::setup::{self, Choice, Data, Wish};
use inkswitch_core::steps::Steps;
use inkswitch_core::{inside, releases, remove, update, Profile, Revisions};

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

/// Answers for a reader whose flash is this one.
fn answer(flash: &mut [u8], ask: Ask) -> Answer {
    let place = |offset: u32, length: usize| offset as usize..offset as usize + length;
    match ask {
        Ask::Address => Answer::Address(String::new()),
        Ask::Compare { offset, bytes } => Answer::Holds(flash.get(place(offset, bytes.len())) == Some(bytes)),
        Ask::Read(range) => Answer::Bytes(flash[place(range.offset(), range.length() as usize)].to_vec()),
        Ask::Ready => Answer::Done,
        Ask::Write { offset, bytes } => {
            flash[place(offset, bytes.len())].copy_from_slice(bytes);
            Answer::Done
        }
    }
}

/// What the lead says of the reader when the write with this number, from 1 on, fails. `None` if it leaves that write out.
fn state(steps: &Steps, backup: &CheckedBackup, flash: &[u8], number: usize) -> Result<Option<State>, Box<dyn Error>> {
    let job = Job { address: "", work: Work::List(backup.before(), steps) };
    let mut flash = flash.to_vec();
    let (mut look, mut given) = (Look::default(), Answer::Begin);
    let found = loop {
        match look.next(&job, given) {
            Looked::Ask(ask) => given = answer(&mut flash, ask),
            Looked::Found(found) => break found,
            Looked::No(why) => return Err(why.to_string().into()),
        }
    };
    let (mut lead, mut given) = (Lead::new(&found, "yes").ok_or("no lead")?, Answer::Begin);
    loop {
        given = match lead.next(&job, given) {
            Led::Ask(Ask::Write { .. }) if lead.place(&job).is_some_and(|at| at.number == number) => {
                Answer::Failed("cut".to_owned())
            }
            Led::Ask(ask) => answer(&mut flash, ask),
            Led::Stopped(stopped) => return Ok(Some(stopped.state)),
            Led::Done => return Ok(None),
        };
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [what, profile, out, flash, rest @ ..] = args.as_slice() else {
        return Err("see the head of this file".into());
    };
    let folder = Path::new(profile);
    let read = |file: &str| fs::read_to_string(folder.join(file));
    let profile = Profile::parse(&read("reader.toml")?, &read("partitions.csv")?)?;
    let rules = read("../firmwares.txt")?;
    let flash = fs::read(flash)?;
    let now = backup(&profile, flash.clone())?;
    let steps = match (what.as_str(), rest) {
        ("install", [loader, menu, names @ ..]) => {
            let reader = inside(std::slice::from_ref(&profile), &profile.chip, flash.clone());
            let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
            install::plan(&profile, &reader, &now, &built, names, &rules)?.steps
        }
        ("remove", [sold, keep]) => {
            let sold = backup(&profile, fs::read(sold)?)?;
            remove::plan(&profile, &now, &sold, keep.parse()?, "")?.steps
        }
        ("add", [image, name, slot @ ..]) => {
            let released = Released::new(&profile, Revisions::new("v0.2", [0; 3]), &fs::read(image)?)?;
            let slot = slot.first().map(|s| s.parse()).transpose()?;
            add::plan(&profile, &now, &released, name, slot, "")?.steps
        }
        ("setup", [loader, menu, first, first_name, second, second_name, start]) => {
            let reader = inside(std::slice::from_ref(&profile), &profile.chip, flash.clone());
            let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
            let released = |file: &String| -> Result<Option<Released>, Box<dyn Error>> {
                let is_kept = file == "keep";
                let new = || Ok(Released::new(&profile, Revisions::new("v0.2", [0; 3]), &fs::read(file)?)?);
                if is_kept {
                    Ok(None)
                } else {
                    new().map(Some)
                }
            };
            let new = [released(first)?, released(second)?];
            let [first, second] = &new;
            let choice = |new, name| Option::map_or(new, Choice::Keep(Some(name)), |new| Choice::New(new, name));
            let choices = [choice(first.as_ref(), first_name), choice(second.as_ref(), second_name)];
            let known = releases::releases(&read("../releases.toml")?, std::slice::from_ref(&profile.model))?;
            let wish = Wish { choices, start: Some(start.parse()?) };
            let setup = setup::plan(&profile, &reader, &now, &built, wish, Data { known: &known, rules: &rules })?;
            let anchors = setup.anchors.iter().map(|anchor| match anchor {
                Some(a) => format!("{:?} {}\n", a.standing, a.slot),
                None => "Nothing 0\n".to_owned(),
            });
            fs::write(Path::new(out).join("anchors.txt"), anchors.collect::<String>())?;
            setup.steps
        }
        ("update", [loader, menu]) => {
            let built = Built { loader: fs::read(loader)?, menu: fs::read(menu)? };
            update::plan(&profile, &now, &built, &rules)?.steps
        }
        _ => return Err("see the head of this file".into()),
    };
    let mut list = String::new();
    for (i, write) in steps.writes("yes").unwrap_or_default().iter().enumerate() {
        fs::write(Path::new(out).join(format!("{i}.bin")), &write.bytes)?;
        let state = match state(&steps, &now, &flash, i + 1)? {
            Some(state) => format!("{state:?}"),
            None if flash.get(write.range()) == Some(write.bytes.as_slice()) => "Skipped".to_owned(),
            None => return Err(format!("the lead leaves out write {i}, and the flash does not hold it").into()),
        };
        writeln!(list, "{i} {:#x} {state} {:?}", write.offset, write.part)?;
    }
    fs::write(Path::new(out).join("list.txt"), list)?;
    Ok(())
}
