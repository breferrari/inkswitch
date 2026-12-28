---
id: ISW-21
title: Make the installer remove inkswitch
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:28Z'
updated_date: '2026-12-28T23:32:07Z'
field_updated_at:
  status: '2026-12-28T13:04:59.782Z'
  assignee: '2026-12-28T12:34:41.738Z'
  content: '2026-12-28T23:32:07.812Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-20
  - ISW-38
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
  - decision-7
ordinal: 21000
workflow_history:
  - at: '2026-12-27T22:54:30Z'
    status: To Do
  - at: '2026-12-28T12:34:41Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T13:04:59Z'
    from: In Progress
    status: To verify
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'remove', as the contract and plan.md have it. The list of writes comes from the core (FR-015, FR-020). restore is ISW-38.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After remove, the kept firmware starts and its own update works
- [ ] #2 On a reader, after remove the loader and the table equal the originals byte for byte
- [x] #3 In the emulator, each cut between two steps of remove, and inside the copy, leaves a firmware that starts, for each slot kept and each slot chosen before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The command: inkswitch remove --keep <1|2> --backup <new file> --originals <file>. It is behind the feature 'install' (decision-10).

Before the yes:
1. check has no reason to refuse, and the reader has inkswitch's table.
2. The originals pass: hashes, the same chip and reader, a whole loader that is not ours, and a table that is the shipped one of the profile. The file is <backup>.originals, or the full backup from before the install, of which the same first 36 KB are taken.
3. A full backup into the new file, compared with the chip. A file that is there already is refused, unless an earlier remove began from it (<file>.remove says so): then this run goes on from it.
4. The core makes the list from that backup. It refuses if the kept slot holds no whole firmware or an update that has not said yet that it works.
5. The question names the firmware that stays and the one that goes, says that the one that goes is then only in the new backup, and what a cut does. Then a typed yes.

The list, as plan.md has it. Steps that would change nothing are left out:
a. otadata, then the record, name the kept slot.
b. If the second one is kept: a copy of it into the first slot.
c. otadata, then the record, name the first slot.
d. The first sector of 0x7D0000 and of 0x7F0000 is cleared. What is left there must not look like a firmware, neither to a loader nor to a later install.
e. The original table, then the original loader.
A record that cannot be read, or is from a later version, is not written: the loader goes by otadata.

After each write the chip compares. A failure stops it as it stops an install: no restart, the command to run again, and the way back with restore.

What install and remove share (the loop over the list, where a run goes on, the note beside the backup) moves to one file in installer/cli/src/write/.

Tests first:
- Core: the list for each slot kept and each slot chosen before. The last flash has the originals byte for byte, the kept firmware first, and nvs, littlefs and coredump untouched. After each write, the slot that otadata names is whole. Each refusal.
- Command: each write failing in turn in four ways, for both slots kept, then a second run.
- The gap from ISW-38: another reader on the cable after the yes, for restore and for remove.
- Emulator: the flash started after each step and at three points inside the copy, for each slot kept and each chosen before. Then remove through the real esptool, straight and killed, and an update by the test app that stayed.

Criteria 1 and 2 also need a try on the maintainer's reader, with their own yes. So the task ends in To verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-27: remove is offered only after both new criteria are met. What is left at the shipped place of the second slot, 0x7F0000, must not look like an image. A failed write is never tried again by itself.

From the review of ISW-27: the start of 0x7F0000 is inside our second slot, so it is wiped only after otadata and the record name the first slot, and before the table is written.

From ISW-33: remove also clears the start of our second slot, 0x7D0000. What is left of an app there makes install refuse the next backup, because it looks like an install that was cut.

Split on 2026-12-28: restore is ISW-38, with what was criterion 1 here.

From mind's review of the plan, 2026-12-28:
- The table on the reader has to be exactly the installed one of a known profile. Then a record that cannot be read does not matter, and the question says that the names could not be read.
- All that is written comes from the new backup. A run that goes on makes no backup: one of a half-removed reader must never replace the good one.
- After a cut in the loader or the table, the way back is 'inkswitch restore' with the new backup, and the esptool line.
- The originals, or the full backup that stands in for them, hold no inkswitch.
- The contract says what 'removed' means: the menu app's and the record's bytes stay in the end of the shipped second slot, and the kept firmware may be in another slot than before the install.

From inkslate's review of the plan, 2026-12-28:
- Step 1 of the plan is for a first run only. A run that goes on takes a reader that is as the backup, or as a cut of the list leaves it, a damaged table included. Tested at the cut inside the table, and at the one between the table and the loader.
- Before the copy, the second slot is compared with the backup. Before the second slot is cleared, the first is compared with what the list put there.
- The record does not count when a run looks for its place in the list, because the menu may have changed it. What counts for it is only that it is gone at the end.
- A last step after the loader clears the menu app and the record, 0xF90000 to 0xFD0000. So nothing of inkswitch stays, and the note above about its bytes is void.
- If the owner chose another firmware in the middle, the words say that the reader is fine, and to begin again with a new file.
- On a reader, the kept firmware's own update is high on the list of the try.

Evidence, 2026-12-28:
- Criterion 3: tests/emulator/remove.py, 132 of 132 starts, see docs/proofs/remove-in-the-emulator.md. The Rust tests look at the same for each cut, and at a second run after it.
- Criterion 1, in the emulator only: the app that stayed updated itself in all five cases. Open for a released firmware on a reader.
- With the real esptool 5.7.0 against the emulated chip: tests/emulator/chip.py, 52 of 52, also killed inside the loader and inside the copy.
- Seven deliberate faults. Six made a test fail at once. The seventh, no look at the first slot before the second is emptied, had no test, and has one now, for install too.

To try, for criteria 1 and 2, on the maintainer's reader and with their own yes for that run. It needs a reader with inkswitch on it, so it comes after the tries of ISW-20 and ISW-38:
1. inkswitch check. If its second question fails, or a firmware shows on the screen before the end, stop.
2. In a build with the feature install: inkswitch remove, with a new file and the .originals from the install.
3. Look whether the kept firmware starts, with its settings.
4. inkswitch backup again. Its first 36,864 bytes have to equal the .originals file.
5. Let that firmware update itself, and look whether it starts.

What it waited for is there: ISW-20 and ISW-38 were tried on the reader on 2026-12-29. Criteria 1 and 2 can be tried now, with the owner's yes. Time a start and a wake without inkswitch right after it, for ISW-54.
<!-- SECTION:NOTES:END -->
