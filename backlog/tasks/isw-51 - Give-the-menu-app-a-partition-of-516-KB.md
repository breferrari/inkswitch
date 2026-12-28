---
id: ISW-51
title: Give the menu app a partition of 516 KB
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T22:18:18Z'
updated_date: '2026-12-28T23:21:02Z'
field_updated_at:
  status: '2026-12-28T23:14:46.629Z'
  assignee: '2026-12-28T22:18:27.820Z'
  content: '2026-12-28T23:21:02.396Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/plan.md
ordinal: 45000
workflow_history:
  - at: '2026-12-28T22:18:22Z'
    status: To Do
  - at: '2026-12-28T22:18:27Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T22:33:11Z'
    checked: {ac: [1]}
  - at: '2026-12-28T22:50:53Z'
    from: In Progress
    status: To verify
    checked: {ac: [2, 3, 4]}
  - at: '2026-12-28T23:14:46Z'
    from: To verify
    status: Done
    checked: {ac: [5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Decided by the maintainer on 2026-12-28: the menu gets room for touch, for writing a firmware back and for freeink-sdk as a library. It is cheap now, because one reader has today's table.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The profile's table has the menu at 0xF50000 with 0x7E000, and two slots of 0x7A0000 at 0x10000 and 0x7B0000
- [x] #2 install, add and remove work with it in the emulator, each with its cuts, and the released CrossPoint starts from both slots
- [x] #3 check on a reader with the earlier table says what it is, and install, add and remove write nothing to it
- [x] #4 The README, the plan and the contract say the new sizes
- [x] #5 On the maintainer's reader, restore brings back the state before inkswitch, and install writes the new table
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Test first: the profile's new table in the shared test data and the lists of writes, then the profile. No other place holds the offsets, except test data, tests/emulator/chip.py and tests/emulator/install.rs of the CLI.
2. A test for a reader with the earlier table and inkswitch's loader: check names it, and install, add and remove refuse before any write.
3. Emulator, all of it again: install.py, add.py, remove.py, back.py, released.py, chip.py, run.py, keys.py. The second slot now moves 256 KB down instead of 128 KB, and still overlaps its old place, so install's order stays and its cuts are tried again.
4. Documents: plan.md, README, the contract. The proofs keep the sizes they were made with.
5. The one reader that has the earlier table gets no migration in the installer. The order there, each write with the owner's own yes:
   a. Two backups: the one from before the install, checked against its sum again on the day, is what is written back. A new one of the reader as it is now is made before the first write.
   b. `restore` with the first one, by the new installer. It is also the try of ISW-38. What nvs and littlefs hold goes back to the time before the install. The card is not touched.
   c. Without inkswitch: a video of a start and of a wake, with the same firmware and the same book. This is the baseline of ISW-9.
   d. A normal install with the new table. The same two videos, and Reset alone, without Power.
   If the restore is cut: a reader whose loader is damaged shows itself in download mode or is brought there with Left and Reset. One that starts something is reached as today, when esptool found it with a firmware running. Then `restore` again. Behind it stands esptool alone with the same file, as ISW-3 did it on this reader.
6. What a build with the new table does on a reader with the earlier one. The loader and the menu take every offset from the table on the reader, so neither carries one. `check` calls the table unknown. `restore` leaves a refusal because of the table aside, so it is the command that still works there. A test covers it, next to those of point 2.
Room: a slot has 7,995,392 bytes. The largest X4 Pro image in the research has 6.79 MB, so 1.2 MB are left over it. CrossInk 2.1.0 has 5,870,176 bytes and CrossPoint 2.1.0 has 5,360,960. This margin goes into plan.md too, because more room for the menu is taken from it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
check on a reader with the table of another build says so, and what to do: restore the backup from before that install, then install again. It knows the other build by its loader, so no old table is kept in the installer. In the emulator the restore of this branch brought such a chip back to its backup, see another_table in chip.py. add_lists.txt changed in 23 of 240 lines, and in those only the offset of the second slot.

In the emulator, all as expected: run.py 22 cases, keys.py 40, install.py 106 starts, add.py 78, back.py 862 with 404 cuts, and remove.py, released.py and chip.py. released.py has CrossPoint 2.1.0 in the first slot. The second slot with the new offset was started with the test apps.
To try on the reader: point 5 of the plan.

In chip.py the restore over another build's table went wrong in the test at first: it called install without --backup. Corrected, 5 of 5 in both cases, and the rest of that run had no other fault.
CrossPoint 2.1.0 from the second slot, by hand in the emulator: it starts and shows its home. The script of released.py does not get into the book from there, with the earlier table neither. Not explained: the picture shows the home screen after the tap on the file.

On the maintainer's reader on 2026-12-29: docs/proofs/two-firmwares-on-a-reader.md.

The contracts hold no size and no offset of a slot, so none changed (criterion 4).
<!-- SECTION:NOTES:END -->
