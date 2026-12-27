---
id: ISW-6
title: Read a reader's whole flash and restore it with a current esptool
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:53:52Z'
updated_date: '2026-12-27T23:03:37Z'
field_updated_at:
  content: '2026-12-27T22:55:02.710Z'
  status: '2026-12-27T23:03:37.282Z'
  assignee: '2026-12-27T23:03:37.282Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P1. On the maintainer's X4 Pro, with their yes for the write (principle III): read 0 to 16 MB in one go with esptool 5.7 or later, compare with the chip's MD5 and with the backup of 2026-12-27, write it back, read again. Result in docs/proofs/p1-read-restore.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A full read succeeds and its hash equals the chip's MD5
- [ ] #2 After the restore a second read equals the first
- [ ] #3 The note names the reader, the firmware, the esptool version and the times
<!-- AC:END -->
