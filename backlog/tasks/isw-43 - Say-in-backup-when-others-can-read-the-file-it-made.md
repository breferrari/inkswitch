---
id: ISW-43
title: Say in backup when others can read the file it made
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T14:50:55Z'
updated_date: '2026-12-28T17:39:24Z'
field_updated_at:
  status: '2026-12-28T17:39:24.766Z'
  assignee: '2026-12-28T17:39:24.766Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 39000
workflow_history:
  - at: '2026-12-28T14:50:58Z'
    status: To Do
  - at: '2026-12-28T17:39:24Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-41. Some disks take the rights of a file and do not have them. On such a disk backup says nothing today, and install refuses the same place later. On a Mac a FAT disk is not such a case: there it belongs to whoever mounted it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 backup looks at the rights of the file after it was made, and says so if others can read it
<!-- AC:END -->
