---
id: ISW-20
title: Make the installer install inkswitch and add a firmware
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:26Z'
updated_date: '2026-12-28T23:17:58Z'
field_updated_at:
  status: '2026-12-28T23:17:58.529Z'
  assignee: '2026-12-28T10:52:19.861Z'
  content: '2026-12-28T23:17:58.529Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-16
  - ISW-19
  - ISW-33
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
  - decision-7
  - decision-6
ordinal: 20000
workflow_history:
  - at: '2026-12-27T22:54:28Z'
    status: To Do
  - at: '2026-12-28T10:52:19Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T11:18:06Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 3, 4]}
  - at: '2026-12-28T23:17:58Z'
    from: To verify
    status: Done
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'install' and 'add'. The core makes the list of writes and refuses to make one without a checked backup and a yes. The adapter writes what the list says and nothing else. 'add' writes the copy to the card's folder when the card is reachable (FR-007 to FR-009, FR-013).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test shows no esptool write command is issued without a checked backup and a yes
- [x] #2 On a reader, after install the firmware it had starts with its books and settings, and after add both are in the boot menu
- [x] #3 The originals are saved before the first write, equal the backup's first bytes up to the end of the table, never reach nvs, and are not made from a reader that has our loader
- [x] #4 In the emulator, each cut between two steps of install, or while a firmware is moved, leaves a firmware that starts
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
This task is install. add is a task of its own since 2026-12-28, with the part of criterion 2 that is about it.

What esptool 5.7.0 does, read in its source: verify-flash asks the chip for the MD5 of a region, so a comparison takes seconds. write-flash says which sectors it erases, from the first to the last one of the write, and compares the MD5 after it. Every write of the list begins on a sector and fills whole ones, so nothing beside it is erased. The stub on the chip erases as it writes; its own source was not read.

The command: inkswitch install --backup <file> --build <folder>. The folder has the loader and the menu app of a build, until a release carries them. --name gives a name, once for each firmware. Without it the command asks, and suggests one.

1. The backup passes check, and check finds no reason to refuse the reader. The MAC address of both is the same.
2. The core makes the plan. It says what is on the reader, what moves, what is not whole and may be overwritten, that nobody tried this on a reader yet, that it has to be charged and stay on the cable, and what a cut does.
3. A typed yes. --yes gives it in a script.
4. The originals are written beside the backup, with a description, for the owner only. A note beside the backup says that an install began.
5. The parts that install touches are compared with the backup by the chip. If they are the same, it begins at the first write. If not, they are read, and the core says where to go on, or that somebody else wrote to the reader. Then nothing is written.
6. Each write is one start of esptool, never tried again, and compared by a second start. Before a second firmware moves, the first slot is compared again.
7. The reader restarts. After a failure the last line says: run it again with the same backup.
There is no stop after the loader: a firmware that starts in the middle may change otadata, and then the list cannot go on.

Tests first, against the stand-in for esptool, which gets a flash that it writes to:
- no write-flash in its log without a checked backup, the same reader and a yes, for each refusal
- the whole argument list of a write: keep for mode, frequency and size, and never force, erase or encrypt
- the flash at the end is what the core's list gives, and nvs, littlefs and coredump are as they were
- esptool fails at each write in turn, before and in the middle of it: the second run ends in the same flash
- the originals are the first bytes of the backup, are there before the first write, and are not made from a reader with our loader

Where the emulator ends: everything above runs against the stand-in, on a file. No command of this task is started with a real port by an agent. Criterion 2 is the try on the maintainer's reader. It needs their own yes for that run, in this session, and a new checked backup. So the task ends in To verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-18: the battery cannot be read over USB, and a write at 0x0 that is cut off can leave a reader that does not start. The question before a write has to say "charged and on the cable".

From the review of ISW-18 and ISW-19: check knows our loader by the text "inkswitch loader: ", which another loader could carry. Before install or remove decides from that, use the description that ESP-IDF puts into a bootloader. A write gets a function of its own that never tries again. A backup counts only if check --backup passes it, and its MAC address is that of the reader.

From ISW-27: a firmware in the shipped second slot, 0x7F0000, moves to 0x7D0000. The places overlap, so the source is the backup. If that firmware is the only one or the one that runs, the plan has to say what starts while it is moved. Ask for a name for each firmware, and suggest one. Say that the originals file belongs with the backup. The profile's loader_as_shipped is not needed any more (decision-7): take it out, or say what still uses it.

From the review of ISW-27: compare a moved firmware with the backup's bytes before the table changes. check says which names were inherited after an update and not given, because they are guesses. The originals and their description are for their owner only, and the program never prints the MAC address.

Split on 2026-12-28: ISW-33 makes the list of writes and rehearses it in the emulator, which is criterion 4 and the part of 1 and 3 that needs no reader. Here stay the adapter that writes, the question and the yes, add, and the try on a reader. Nothing here runs on a reader without the maintainer's own yes for that run.

From ISW-33: installer/core/src/install.rs gives the plan, its writes for a typed yes, and where to go on after a cut. To do here: compare the parts of the reader with the backup before the first write, and the first slot again before a second firmware moves. Look first whether esptool can ask the chip for the MD5 of a region. The loader is written before the table, so there is a place to stop and see whether it starts: decide whether to use it.

From the review of ISW-33: the question before the yes names each slot in Plan::broken, and says that its content may be overwritten and stays in the backup. Whether the shipped loader starts an image whose hash does not fit is unverified.

From inkslate's review of ISW-33:
- Leave a note beside the backup when an install begins from it. If the move of the second firmware is cut right after the erase, a new backup looks like a reader with one firmware, and nothing tells the owner that the second is only in the old backup.
- Confirm that esptool's erase before a write stays inside the sectors of that write. Going on after a cut rests on it.
- Rehearse once with an image longer than 0x20000, so that the overlap of the second firmware with its old place is seen in the emulator too.

From mind's review of the plan:
- Whether install is on main before the try on a reader is the maintainer's to decide (principle II). Asked on 2026-12-28.
- restore is not built, so the question before the yes, the failure message and the README give the esptool command of P1 that writes the backup back. The README does not list install under 'Try what is there' until it was tried.
- A rule in the core with its own test: no write of install touches nvs, littlefs or coredump, whatever the list says.
- --yes stays out of install until the try on a reader.
- The reason for no stop after the loader stands in the code. The note that an install began holds the date and the step, and no address.

Built on 2026-12-28.
Criterion 1: installer/cli/tests/install.rs. No write-flash is in the stand-in's log without a yes, a checked backup of the same reader, and a reader as the backup has it. The code was broken on purpose in three places, and the tests failed each time.
Criterion 3: the same file, and installer/core/tests/install.rs for a backup with our loader.
Criterion 4: tests/emulator/install.py, 106 of 106 starts, again after the change to the core.
tests/emulator/chip.py runs backup and install through the real esptool against an emulated chip, also with a cut and a second run: docs/proofs/install-through-esptool.md.
After a failure in the middle the reader stays in download mode, and is not restarted as the plan said: a firmware that runs then may change otadata.
install is behind the Cargo feature 'install', so the default build cannot write.
To try, criterion 2 without its part about add, which is ISW-35. It needs the maintainer's own yes for the run and a new checked backup:
1. cargo run -p inkswitch -- backup <file>
2. A folder with bootloader.bin and inkswitch_menu.bin of the two builds
3. cargo run -p inkswitch --features install -- install --backup <file> --build <folder>
4. The firmware that was there starts with its books and settings

The order of the try, which replaces the one above, from the review:
1. check, which only reads. Every start of esptool after the first has to find the reader in download mode, without a firmware on the screen in between. If one does not, stop: install must not be run.
2. A new backup, and check --backup with it.
3. install, in a build with the feature.
4. The firmware that was there starts with its books and settings.
Since the review: only the first start of esptool resets the chip. The loader is built with the flash clock that the shipped loader has in its header, 40 MHz, and install refuses a build with other flash settings. After a failure the words say what a reset does. A reader that has inkswitch whole, and whose record the menu app wrote since, is told so.

Since the second review: esptool's stub keeps running between two starts (--after no-reset-stub), so nothing resets the chip between the first start and the last. A plain no-reset ends the stub with a reset by software. What check shows on a reader, in this order: that the second start connects at all, since that rests on the running stub, and that no firmware appears on the screen before the end. If either is not so, install must not be run.

To measure at the try too, from the review of PR 30: the time from Reset to the first picture of the menu, with a firmware whose version is found and with one whose version rule finds nothing.

Tried on the maintainer's reader on 2026-12-28, with their yes: docs/proofs/install-on-a-reader.md. The firmware that was there starts with its book, and both are in the boot menu. Criterion 2 stays open for its part about add, which is ISW-35.

On the maintainer's reader on 2026-12-29: docs/proofs/two-firmwares-on-a-reader.md.
<!-- SECTION:NOTES:END -->
