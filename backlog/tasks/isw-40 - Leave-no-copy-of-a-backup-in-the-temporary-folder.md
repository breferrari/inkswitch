---
id: ISW-40
title: Leave no copy of a backup in the temporary folder
status: To Do
assignee: []
created_date: '2026-12-28T12:34:36Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-38
ordinal: 36000
workflow_history:
  - at: '2026-12-28T12:34:38Z'
    status: To Do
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
