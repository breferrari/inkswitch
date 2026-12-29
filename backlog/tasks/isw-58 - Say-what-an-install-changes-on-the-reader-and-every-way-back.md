---
id: ISW-58
title: Say what an install changes on the reader, and every way back
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:21Z'
updated_date: '2026-12-29T01:54:26Z'
field_updated_at:
  status: '2026-12-29T01:54:26.907Z'
  assignee: '2026-12-29T01:54:26.907Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Somebody who installs inkswitch lets it change the loader and the partition table. They should know that before, in plain words, and find every way back on one page: remove, restore, esptool alone, and a reader that no longer starts. The README links to it from the installer's commands. The guide of ISW-22 is about going from one firmware to two.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One page names what is replaced, what moves and what stays
- [ ] #2 It has each way back with its command, what it needs and what is lost by it
- [ ] #3 Each way back was tried, in the emulator or on a reader, and the page's proof says which
- [ ] #4 The README links to it
<!-- AC:END -->
