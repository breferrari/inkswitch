---
id: ISW-40
title: Leave no copy of a backup in the temporary folder
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:34:36Z'
updated_date: '2026-12-28T13:15:27Z'
field_updated_at:
  status: '2026-12-28T13:15:27.759Z'
  assignee: '2026-12-28T13:15:27.759Z'
  content: '2026-12-28T13:15:27.759Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
esptool gets the bytes to compare and to write as files in a folder of the program, in the computer's temporary folder. For restore that is the whole backup, with the reader's saved networks in it. The folder is for its owner only and is removed at the end, but not when the program is killed. Found in the review of ISW-38.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the program starts, it removes the folders that killed runs of the same user left, and no folder of a run that still goes on
- [ ] #2 The README says where such a copy can lie, and until when
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Each run holds a lock on a file in its folder in the temporary folder, for as long as it runs. The system gives the lock back when the program ends, also when it is killed. So no process number is trusted, which another program may have by then.
2. At its start, before it makes a folder of its own, a run looks at each folder there whose name is inkswitch-<number>-<number>. It removes one if all of this holds: it is a folder and no link, it has the owner of the run's own new folder, nobody else has rights to it, and its lock is free. A folder without a lock file is left alone, because a run may be making it right now.
3. A failure to remove one is told, with its path, and does not stop the command.
4. The README says where such a copy can lie, what is in it, and that the next run removes it.

Tests first: a folder that a killed run left goes away, one of a run that still goes on stays, and so do a link, a folder without a lock, and one with another name. The killed run is a real process that the test kills.
<!-- SECTION:PLAN:END -->
