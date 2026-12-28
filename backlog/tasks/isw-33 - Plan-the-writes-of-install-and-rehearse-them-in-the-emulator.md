---
id: ISW-33
title: Plan the writes of install and rehearse them in the emulator
status: Done
assignee: []
created_date: '2026-12-28T10:36:37Z'
updated_date: '2026-12-28T10:45:31Z'
field_updated_at:
  status: '2026-12-28T10:45:31.410Z'
  assignee: '2026-12-28T10:45:31.410Z'
  content: '2026-12-28T10:45:26.639Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies: []
ordinal: 31000
workflow_history:
  - at: '2026-12-28T10:36:39Z'
    status: To Do
  - at: '2026-12-28T10:36:57Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T10:45:26Z'
    checked: {ac: [1, 2, 3, 4]}
  - at: '2026-12-28T10:45:31Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The part of install that needs no reader. installer/core makes the list of writes from a checked backup, the names and what is built, and never acts. The emulator starts the flash as it is after each step of that list. No code here talks to a reader: ISW-20 does, after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The core makes no list without a backup that passed its check, a name for each firmware and a yes, and refuses what check refuses
- [x] #2 No write in the list touches nvs, littlefs or coredump, and the original loader and table are in the list of what to save before the first write
- [x] #3 In the emulator, the flash after each step of the list starts a firmware, for a firmware in the first slot, in the second, and in both, with each one chosen
- [x] #4 The list, run again from the same backup after a cut at any step, ends in the same flash
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The source of every byte is the checked backup, or what we build. Nothing is copied from the reader, so the list can be run again after a cut.

Which slot a firmware ends in:
- One firmware, whole: the first slot. If it is in the second as shipped, it goes to 0x10000. The place it comes from stays whole until it is there.
- Two, both whole: each keeps its slot, and the second moves from 0x7F0000 to 0x7D0000.
- None whole, or one longer than 0x7C0000: refuse.

The list:
1. Save the originals, 0 to the end of the table. Not a write to the reader.
2. One firmware in the second slot: write it to the first slot, compare, then let otadata name the first.
   Two, and the second is chosen: let otadata name the first, so that the first starts while the second moves.
3. Two: write the second firmware to 0x7D0000, compare with the backup.
4. The menu app, then the record with the names. Both lie in the end of the shipped second slot.
5. The table, then the loader, each compared. In this order the shipped loader meets our table, and that has to be seen to start a firmware.
6. Two, and the second was chosen: let otadata name the second again.
otadata is written into the sector that does not count, so a cut leaves the old entry. An entry that is new or on trial is refused: start that firmware once and make a new backup.

A cut between two steps leaves a firmware that starts. A cut inside the table or the loader does not: download mode and the backup bring the reader back, and the question before the yes says so.

Built in this order, test first:
a. installer/core/src/install.rs: the list, as data. Encoding the record and an otadata entry, checked against common/testdata and flash.py.
b. A small program under installer/core/examples that writes the flash after each step to files. It opens no port.
c. tests/emulator/install.py: starts each of those flashes, with ESP-IDF's own loader in the place of the shipped one, and again with each step cut in its middle where a start is promised.
d. plan.md gets the order in place of 'ISW-20 plans the order'.

Where the emulator ends: this task has no code that writes to a reader. The adapter for esptool, the question and the yes, and add are ISW-20. Nothing of that runs on a reader without the maintainer's own yes, given for that run, after a new backup that was checked.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of the plan:
- Refuse a backup whose loader is ours or whose table is not the shipped one: one made after a cut passes its own check, and holds the half-installed state. After a cut the message says: run it again with the same backup, and do not make a new one.
- The list picks the sector of otadata that does not count, with the sequence number and checksum that ESP-IDF expects. The rehearsal cuts inside that write too.
- plan.md says which loader stands for the shipped one. The reader's own is in a private backup and stays out, so the step between the table and the loader is confirmed only on a reader.
- What install shows before the yes, and the README for the makers of a firmware, say that a single firmware from the second slot ends in the first.

Changed from the plan after inkslate's review: the loader comes before the table, otadata is written whenever it does not name the first slot, the record follows otadata, and a second run goes on where the first was cut. Built with 8 tests of the list and 106 starts in the emulator. Not shown: the shipped loader, a real flash chip, released firmwares.
<!-- SECTION:NOTES:END -->
