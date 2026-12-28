//! Runs the installer's commands against an emulated chip, for `tests/emulator/chip.py`.
//!
//! `emulated_chip <TCP port of the chip on this computer> <command> ...`
//!
//! It cannot reach a reader: the one port that it knows is a socket on this computer.
use std::error::Error;
use std::process::ExitCode;
use std::{env, io};

use inkswitch::{profiles, run, Port};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let number: u16 = args.next().ok_or("see the head of this file")?.parse()?;
    let usb = profiles()?.first().ok_or("there is no profile")?.usb;
    let port = Port { name: format!("socket://127.0.0.1:{number}"), usb };
    let args: Vec<String> = args.collect();
    let end = run(&args, &[port], &mut io::stdin().lock(), &mut io::stdout())?;
    Ok(ExitCode::from(end as u8))
}
