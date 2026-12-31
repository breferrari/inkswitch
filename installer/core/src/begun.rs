//! Which of some lists a reader was cut in. Whoever gives the files once more need not know which slot each was for.

use crate::backup::CheckedBackup;
use crate::steps::Steps;

/// So much of an app image says which one it is: its header, its version and the hash of its code are in it.
const TELLS: usize = 0x120;

/// What a reader says of some lists that all begin from one backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Begun {
    /// It is as the backup has it.
    Nothing,
    /// A cut in this list leaves it, or the list is done.
    Here(usize),
    /// A cut in the same write of each of these leaves it, and not enough of that write is there to tell them apart.
    Either(Vec<usize>),
    /// No cut in any of them leaves it.
    Neither,
}

/// Holds a reader against lists. `reader` is as long as the flash, and only its bytes in [`Steps::compared`] count.
#[must_use]
pub fn begun(lists: &[&Steps], backup: &CheckedBackup, reader: &[u8]) -> Begun {
    let is_same = |steps: &&Steps| {
        steps.compared().iter().all(|range| {
            let begin = range.offset() as usize;
            reader.get(begin..begin + range.length() as usize) == Some(backup.bytes(*range))
        })
    };
    if lists.iter().any(is_same) {
        return Begun::Nothing;
    }
    let fits: Vec<(usize, usize)> =
        lists.iter().enumerate().filter_map(|(i, steps)| Some((i, steps.done(backup, reader)?))).collect();
    let Some(far) = fits.iter().map(|(_, done)| *done).max() else { return Begun::Neither };
    let there = |i: usize| lists.get(i).and_then(|steps| steps.all().get(far)).map_or(0, |w| w.begins(reader));
    let ways: Vec<usize> = fits.iter().filter(|(_, done)| *done == far).map(|(i, _)| *i).collect();
    let most = ways.iter().map(|i| there(*i)).max().unwrap_or(0);
    let longest: Vec<usize> = ways.iter().copied().filter(|i| there(*i) == most).collect();
    match (ways.as_slice(), longest.as_slice()) {
        ([one], _) => Begun::Here(*one),
        (_, [one]) if most >= TELLS => Begun::Here(*one),
        _ => Begun::Either(ways),
    }
}
