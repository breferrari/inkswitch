use crate::answers::{Answers, Stop};
use crate::chip::{Chip, FuseRegister, Operation, SecurityInfo};
use crate::report::{Lock, Note, Refusal, Report};

/// Adds every lock that is set, from the security information and the fuses.
pub(crate) fn locks(chip: &Chip, security: &SecurityInfo, answers: &Answers, report: &mut Report) -> Result<(), Stop> {
    let mut words = [0; 4];
    for (word, register) in words.iter_mut().zip(chip.data) {
        *word = fuse(register, answers, report)?;
    }
    let protected = fuse(chip.write_protect, answers, report)?;
    if protected != 0 {
        report.notes.push(Note::FusesWriteProtected(protected));
    }
    let [data0, data1, data2, data3] = words;
    let bit = |word: u32, n: u32| word & (1 << n) != 0;
    if bit(data0, 12) {
        report.notes.push(Note::ForcedDownloadOff);
    }
    if bit(data0, 13) {
        report.notes.push(Note::UsbOtgOff);
    }
    // Bits 0 and 2 of the flags are secure boot and secure download. The rest has no name here and is still a lock.
    let other = security.flags & !0b101;
    let found = [
        (Lock::SecureBoot, bit(security.flags, 0) || bit(data2, 20)),
        (Lock::FlashEncryption, security.crypt_count != 0 || data1 & (0b111 << 18) != 0),
        (Lock::SecureDownload, bit(security.flags, 2) || bit(data3, 5)),
        (Lock::DownloadModeOff, bit(data3, 0)),
        (Lock::UsbOff, bit(data2, 23)),
        (Lock::UsbDownloadOff, bit(data3, 4) || bit(data3, 31)),
        (Lock::Other(other), other != 0),
    ];
    report.refusals.extend(found.into_iter().filter(|(_, set)| *set).map(|(lock, _)| Refusal::Locked(lock)));
    Ok(())
}

/// A word that cannot be read is a refusal, and counts as 0 here.
fn fuse(register: FuseRegister, answers: &Answers, report: &mut Report) -> Result<u32, Stop> {
    let answer = answers.fuses.get(&register).ok_or(Stop::Ask(Operation::ReadFuse(register)))?;
    if answer.is_none() {
        report.refusals.push(Refusal::FuseUnreadable(register));
    }
    Ok(answer.unwrap_or(0))
}
