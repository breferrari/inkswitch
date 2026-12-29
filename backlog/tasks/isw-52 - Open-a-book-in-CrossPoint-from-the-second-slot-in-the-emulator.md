---
id: ISW-52
title: Open a book in CrossPoint from the second slot in the emulator
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:21:03Z'
updated_date: '2026-12-29T01:17:53Z'
field_updated_at:
  status: '2026-12-29T01:17:53.178Z'
  assignee: '2026-12-29T01:17:53.178Z'
labels: []
dependencies: []
ordinal: 46000
workflow_history:
  - at: '2026-12-28T23:21:07Z'
    status: To Do
  - at: '2026-12-29T01:17:53Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The script of released.py, changed to put CrossPoint 2.1.0 into the second slot, reaches its home but not a page of the book. The last picture is the home again. It is so with the table before ISW-51 too. From the first slot it works. No released firmware reads a book from the second slot in the emulator until this is known.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is known, or what was ruled out is written down
- [ ] #2 released.py runs its courses with the firmware in the first and in the second slot
<!-- AC:END -->
