---
id: ISW-58
title: Say what an install changes on the reader, and every way back
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:21Z'
updated_date: '2026-12-29T01:55:26Z'
field_updated_at:
  status: '2026-12-29T01:55:26.859Z'
  assignee: '2026-12-29T01:54:26.907Z'
  content: '2026-12-29T01:55:26.859Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 51000
workflow_history:
  - at: '2026-12-28T23:30:26Z'
    status: To Do
  - at: '2026-12-29T01:54:26Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T01:55:26Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Somebody who installs inkswitch lets it change the loader and the partition table. They should know that before, in plain words, and find every way back on one page: remove, restore, esptool alone, and a reader that no longer starts. The README links to it from the installer's commands. The guide of ISW-22 is about going from one firmware to two.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One page names what is replaced, what moves and what stays
- [x] #2 It has each way back with its command, what it needs and what is lost by it
- [x] #3 Each way back was tried, in the emulator or on a reader, and the page's proof says which
- [x] #4 The README links to it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Say what the installer replaces, adds, moves and leaves, from the plan's table and the profile. 2. Give each way back with its command, what it needs and what is lost. 3. Say in a proof where each was tried, from the runs there are. 4. Link the page from the installer's commands in the README.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
docs/install-and-ways-back.md, with docs/proofs/ways-back.md. Each way back was tried in the emulator or on a reader, and the proof says which. remove and a write that was really cut off were never seen on a reader: ISW-21 has the first.
<!-- SECTION:NOTES:END -->
