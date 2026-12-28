---
id: ISW-40
title: Leave no copy of a backup in the temporary folder
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:34:36Z'
updated_date: '2026-12-28T13:24:37Z'
field_updated_at:
  status: '2026-12-28T13:23:11.761Z'
  assignee: '2026-12-28T13:15:27.759Z'
  content: '2026-12-28T13:24:37.149Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-38
ordinal: 36000
workflow_history:
  - at: '2026-12-28T12:34:38Z'
    status: To Do
  - at: '2026-12-28T13:15:27Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T13:23:11Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
esptool gets the bytes to compare and to write as files in a folder of the program, in the computer's temporary folder. For restore that was the whole backup, with the reader's saved networks in it. The folder is removed at the end, but not when the program is killed. Found in the review of ISW-38.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No command puts what a firmware keeps for its owner into the temporary folder
- [x] #2 restore refuses, or fails in plain words, if the backup's file changes after its check
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Each run holds a lock on a file in its folder in the temporary folder, for as long as it runs. The system gives the lock back when the program ends, also when it is killed. So no process number is trusted, which another program may have by then.
2. At its start, before it makes a folder of its own, a run looks at each folder there whose name is inkswitch-<number>-<number>. It removes one if all of this holds: it is a folder and no link, it has the owner of the run's own new folder, nobody else has rights to it, and its lock is free. A folder without a lock file is left alone, because a run may be making it right now.
3. A failure to remove one is told, with its path, and does not stop the command.
4. The README says where such a copy can lie, what is in it, and that the next run removes it.

Tests first: a folder that a killed run left goes away, one of a run that still goes on stays, and so do a link, a folder without a lock, and one with another name. The killed run is a real process that the test kills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The plan changed on a point of mind's review: restore gives esptool the backup's own file, so the copy is never made. The lock and the removal of left-over folders are not built. What can still be left there after a kill is pieces of firmware, loader and table, and no command of ours reads nvs into it. So the two criteria of the first plan went, and the two above replace them.

Evidence, 2026-12-28: the stand-in for esptool refuses any file with the owner's data that does not lie beside a backup, in all tests of all commands. With the old code the restore tests fail on it. tests/emulator/chip.py --only restore: 16 of 16 with the real esptool.

Corrected after inkslate's review: a firmware that its owner built can hold a password, so what a killed run leaves is not always free of the owner's data. The README says so, and ISW-41 is the removal.
<!-- SECTION:NOTES:END -->
