---
id: ISW-6
title: Read a reader's whole flash and restore it with a current esptool
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:53:52Z'
updated_date: '2026-12-27T23:22:48Z'
field_updated_at:
  status: '2026-12-27T23:22:48.749Z'
  assignee: '2026-12-27T23:03:37.282Z'
  content: '2026-12-27T23:22:48.749Z'
labels:
  - phase-1
  - US2
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 6000
workflow_history:
  - at: '2026-12-27T22:53:54Z'
    status: To Do
  - at: '2026-12-27T23:03:37Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:09:55Z'
    checked: {ac: [1]}
  - at: '2026-12-27T23:22:48Z'
    from: In Progress
    status: Done
    checked: {ac: [2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P1. On the maintainer's X4 Pro, with their yes for the write (principle III): read 0 to 16 MB in one go with esptool 5.7 or later, compare with the chip's MD5 and with the backup of 2026-12-27, write it back, read again. Result in docs/proofs/p1-read-restore.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A full read succeeds and its hash equals the chip's MD5
- [x] #2 After the restore a second read equals the first
- [x] #3 The note names the reader, the firmware, the esptool version and the times
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Two halves, each with a yes of its own from the reader's owner. The yes to this plan is neither of them.

**Before the reader.** esptool 5.7.0 in an environment of its own, not the installed 4.4. The images go to a folder outside every repository, because they hold saved networks. The note names no MAC address, serial number or network.

**Half A: read. Writes nothing to the flash. Ask first.**

1. The reader is charged and on a data cable. Read the security state: `get-security-info`, and `read-mem` of 0x60007034, 0x60007038 and 0x6000703C for the fuses that command leaves out. Stop if a lock from research-installer.md, section 4, is set.
2. `read-flash 0 0x1000000 first.bin`, in one go and timed, to a new file name. Every call uses `--after no-reset`, so the firmware does not run in between.
3. `verify-flash 0 first.bin`: the chip makes its own MD5 of the 16 MB and esptool compares it with the file. Keep a SHA-256 beside the file.
4. Compare with the backup of 2026-12-27, by partition. Differences where a running firmware writes (nvs, otadata, littlefs, coredump) are expected and noted. A difference in the bootloader, the table or an app slot has to be explained before half B. If it stays unexplained, neither image is written and the work stops there. The last byte is reported on its own: in that backup it was filled in as 0xFF and not read, because the older esptool refused it.
5. Restart the reader. Its owner looks whether it starts as before.

If the read in one go fails, write down how, then read in 1 MB pieces. That gives a backup but does not meet criterion 1 as written, so its owner decides what follows.

**Half B: restore. Writes the whole flash, bootloader and table included. Ask again, only after half A passed.**

6. Make a second copy of `first.bin` in another folder and compare the two, so that the image the restore depends on does not exist only once. The owner uses the reader for a moment and changes a setting. Then `verify-flash 0 first.bin` must fail. Without this, writing back what is there already would pass even if nothing was written.
7. `write-flash --flash-mode keep --flash-freq keep --flash-size keep 0 first.bin`, timed. Without `--force`, `--skip-flashed`, `--diff-with` or `--erase-all`, and with `--after no-reset`.
8. Before the firmware runs again: `read-flash 0 0x1000000 second.bin`, and `cmp first.bin second.bin`.
9. Restart. The owner looks whether it starts, with the setting as it was before step 6.

If the write is cut off, the reader may not start. The way back is download mode, by USB or by holding Left through the release of Reset, and step 7 again. That way was reported by others and is unverified on this reader. This risk is part of what the owner says yes to.

**Result.** `docs/proofs/p1-read-restore.md`: model, firmware and version, esptool version, commands, times, what was seen and what stays unverified. No esptool command that can write a fuse is used.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Half A done on 2026-12-28: 16 MB read in one go in 76.0 s with esptool 5.7.0, and the chip's digest matches the file. Evidence in docs/proofs/p1-read-restore.md. Next is step 6, the restore, after the owner's own yes.

Half B done on 2026-12-28 with the owner's yes. The way back by Left and Reset was tried first. The restore was written, the second read equals the first, and CrossPoint starts. Evidence in docs/proofs/p1-read-restore.md.
<!-- SECTION:NOTES:END -->
