---
id: ISW-51
title: Give the menu app a partition of 516 KB
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T22:18:18Z'
updated_date: '2026-12-28T22:18:27Z'
field_updated_at:
  status: '2026-12-28T22:18:27.820Z'
  assignee: '2026-12-28T22:18:27.820Z'
  content: '2026-12-28T22:18:27.820Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Decided by the maintainer on 2026-12-28: the menu gets room for touch, for writing a firmware back and for freeink-sdk as a library. It is cheap now, because one reader has today's table.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The profile's table has the menu at 0xF50000 with 0x7E000, and two slots of 0x7A0000 at 0x10000 and 0x7B0000
- [ ] #2 install, add and remove work with it in the emulator, each with its cuts, and the released CrossPoint starts from both slots
- [ ] #3 check on a reader with the earlier table says what it is, and install, add and remove write nothing to it
- [ ] #4 The README, the plan and the contract say the new sizes
- [ ] #5 On the maintainer's reader, restore brings back the state before inkswitch, and install writes the new table
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Test first: the profile's new table in the shared test data and the lists of writes, then the profile. No other place holds the offsets, except test data, tests/emulator/chip.py and tests/emulator/install.rs of the CLI.
2. A test for a reader with the earlier table and inkswitch's loader: check names it, and install, add and remove refuse before any write.
3. Emulator, all of it again: install.py, add.py, remove.py, back.py, released.py, chip.py, run.py, keys.py. The second slot now moves 256 KB down instead of 128 KB, and still overlaps its old place, so install's order stays and its cuts are tried again.
4. Documents: plan.md, README, the contract. The proofs keep the sizes they were made with.
5. The one reader that has the earlier table gets no migration in the installer. It goes back with 'restore' and the backup from before inkswitch, by the installer that wrote it, and then gets a normal install. That is also the try of ISW-38. Each write there needs the owner's own yes, and a new checked backup first. A cut in the restore leaves download mode, from which it is run again.
Room: the largest X4 Pro image in the research has 6.79 MB, CrossInk 2.1.0 5,870,176 and CrossPoint 2.1.0 5,360,960 bytes. A slot has 7,995,392.
<!-- SECTION:PLAN:END -->
