//! The names that the menu gives to the firmwares.
use super::there::Now;
use super::{Choice, SetupRefusal};
use crate::install::{shown, InstallRefusal};

/// The names in the menu, also of a firmware that goes in the end.
pub(super) fn names_of(
    choices: [Choice; 2],
    now: &[Option<Now>; 2],
    is_there: bool,
) -> Result<[String; 2], SetupRefusal> {
    let own = |slot: usize| now.get(slot).and_then(Option::as_ref).and_then(|n| n.name.clone()).filter(|n| shown(n));
    // On a reader without inkswitch an empty first slot gets the firmware of the second.
    let copied = !is_there && now[0].is_none() && now[1].is_some() && !matches!(choices[0], Choice::New(..));
    let mut names = [String::new(), String::new()];
    for (slot, name) in (0u8..).zip(names.iter_mut()) {
        let i = usize::from(slot);
        *name = match choices[i] {
            Choice::New(_, given) => {
                check(given)?;
                own(i).unwrap_or_default()
            }
            Choice::Keep(Some(given)) if now[i].is_some() || (slot == 0 && copied) => {
                check(given)?;
                given.to_owned()
            }
            Choice::Keep(None) if slot == 0 && copied => match choices[1] {
                Choice::Keep(Some(given)) => {
                    check(given)?;
                    given.to_owned()
                }
                _ => own(1).ok_or(SetupRefusal::NoName(1))?,
            },
            Choice::Keep(None) if now[i].is_some() => own(i).ok_or(SetupRefusal::NoName(slot))?,
            Choice::Keep(_) => String::new(),
        };
    }
    let last = |slot: usize| match choices[slot] {
        Choice::New(_, given) => given,
        Choice::Keep(_) if slot == 1 && copied => "", // it has moved, or goes
        Choice::Keep(_) => names[slot].as_str(),
    };
    if !last(0).is_empty() && last(0) == last(1) {
        return Err(SetupRefusal::SameName);
    }
    Ok(names)
}

fn check(name: &str) -> Result<(), SetupRefusal> {
    if shown(name) {
        Ok(())
    } else {
        Err(InstallRefusal::Name(name.to_owned()).into())
    }
}
