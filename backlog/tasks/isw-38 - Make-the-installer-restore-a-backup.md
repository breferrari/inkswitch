---
id: ISW-38
title: Make the installer restore a backup
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:20:20Z'
updated_date: '2026-12-28T23:17:59Z'
field_updated_at:
  status: '2026-12-28T23:17:59.910Z'
  assignee: '2026-12-28T12:20:42.749Z'
  content: '2026-12-28T23:17:59.910Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-20
ordinal: 34000
workflow_history:
  - at: '2026-12-28T12:20:22Z'
    status: To Do
  - at: '2026-12-28T12:20:42Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T12:30:35Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 2]}
  - at: '2026-12-28T23:17:59Z'
    from: To verify
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'restore', as the contract has it (FR-011). Split from ISW-21, which keeps remove. It is the way back after an install that was cut inside the loader or the table, so it has to work on a reader whose table is damaged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Without a backup that passes its check, the same reader and a yes, no esptool write command is started
- [x] #2 Against an emulated chip, the flash equals the backup after an install, after a damaged table, and after a restore that was cut and run again
- [x] #3 On a reader, after restore a new backup equals the old one
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The command: inkswitch restore <file> [--other-reader]. It is behind the feature 'install' too, so the default build still has no command that writes (decision-10).

1. The backup passes check: the file is the one that its description describes.
2. The reader is asked what check asks. A damaged or unknown partition table is no reason to refuse here, because that is what restore repairs. Everything else is: no answer, a lock, an unknown chip or flash, a part that cannot be read. The core decides that, with a test for each reason.
3. The backup has the reader's MAC address, or --other-reader is given. The backup is of the same chip, and as long as the flash. No address is shown.
4. The chip compares the whole flash with the file. If they are the same, it says so and writes nothing.
5. The question says: everything on the reader is replaced, books' progress, settings and networks since the backup included. The card and the fuses are not in a backup and stay. If it is cut, the reader does not start until this is run again. What the backup holds, and its date. With --other-reader: this reader gets the other one's settings and networks. Then a typed yes, and no --yes.
6. The reader is looked at again after the yes: the same MAC address.
7. One write of the whole file from 0, with keep for mode, frequency and size, as proof P1 did it on a reader. It is started once. The chip compares it. Then the reader restarts.
8. After a failure the reader stays in download mode, and the words give the command to run again and the esptool command.

What install and restore share moves to one place: loading the backup, the yes, the state after a failure, the words for the way back.

Tests first: against the stand-in for each refusal, a wrong answer to the question, and a write that fails before, in and after it. tests/emulator/chip.py gets a restore after its install, one with a damaged table, and one that is killed and run again.

Where the emulator ends: criterion 3 is a try on the maintainer's reader, with their own yes for that run. So the task ends in To verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From mind's review of the plan:
- --other-reader is a task of its own, ISW-39. Here a backup of another reader is refused.
- The refusal of a locked reader is in the core with a test for restore by name: a whole write onto a chip with encryption on would end it.
- After a failure the words say that running it again is safe, and writes all of it once more.
- After a restore, the note beside the backup gets the line 'restored', if an install began it.
- The order of the try on a reader: check first, as for install.

Evidence, 2026-12-28:
- Criterion 1: installer/cli/tests/restore.rs and installer/core/tests/restore.rs, with a stand-in for esptool. Five deliberate faults (a lock ignored, another chip or reader accepted, no comparison, no yes) each made a test fail.
- Criterion 2: tests/emulator/chip.py, 34 of 34, with the real esptool 5.7.0. See docs/proofs/install-through-esptool.md.
- Without a test: the look at the reader's address a second time, after the yes.

To try, for criterion 3, on the maintainer's reader and with their own yes for that run:
1. inkswitch check. If its second question fails, or a firmware shows on the screen before the end, stop: restore must not be run.
2. A new backup, and check --backup on it.
3. Change something on the reader that a firmware keeps in the flash.
4. In a build with the feature install: inkswitch restore with that backup.
5. A second backup right after it, before a firmware runs if that can be done. Compare the two. A firmware that ran in between changes nvs or otadata, which is no fault of the restore.

On the maintainer's reader on 2026-12-29: docs/proofs/two-firmwares-on-a-reader.md. Instead of a new backup file, the chip's MD5 over the whole flash was compared with the backup's: equal.
<!-- SECTION:NOTES:END -->
