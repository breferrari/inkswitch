---
id: ISW-61
title: Show a version for a firmware whose image names none
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:38Z'
updated_date: '2026-12-29T00:59:24Z'
field_updated_at:
  content: '2026-12-28T23:35:21.199Z'
  status: '2026-12-29T00:59:24.845Z'
  assignee: '2026-12-29T00:59:24.845Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 54000
workflow_history:
  - at: '2026-12-28T23:30:42Z'
    status: To Do
  - at: '2026-12-29T00:59:24Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The menu shows a version for CrossPoint and none for CrossInk 2.1.0, seen on a reader on 2026-12-29. Many images carry the name of a library instead of their own. Find where the version of such a firmware can come from: the owner, the file's name, or the profile.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After add with CrossInk 2.1.0, the menu shows its version, or the task says why it cannot
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Begin with profiles/firmwares.txt, which says where known firmwares keep their version. An entry there may be enough.
<!-- SECTION:NOTES:END -->
