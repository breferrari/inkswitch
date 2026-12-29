---
id: ISW-52
title: Open a book in CrossPoint from the second slot in the emulator
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:21:03Z'
updated_date: '2026-12-29T01:25:05Z'
field_updated_at:
  status: '2026-12-29T01:25:05.171Z'
  assignee: '2026-12-29T01:17:53.178Z'
  content: '2026-12-29T01:25:05.171Z'
labels: []
dependencies: []
ordinal: 46000
workflow_history:
  - at: '2026-12-28T23:21:07Z'
    status: To Do
  - at: '2026-12-29T01:17:53Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T01:25:05Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The script of released.py, changed to put CrossPoint 2.1.0 into the second slot, reaches its home but not a page of the book. The last picture is the home again. It is so with the table before ISW-51 too. From the first slot it works. No released firmware reads a book from the second slot in the emulator until this is known.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause is known, or what was ruled out is written down
- [x] #2 released.py runs its courses with the firmware in the first and in the second slot
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The cause was the script's and not CrossPoint's: the menu's last picture, with the second row marked, passed for CrossPoint's home, so the tap came before CrossPoint was there. released.py now waits for the start of the firmware and for another picture than the menu's, and runs its three courses from each slot: 6 of 6.
<!-- SECTION:NOTES:END -->
