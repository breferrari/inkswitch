---
id: ISW-42
title: Say more exactly what add found and does
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T14:03:07Z'
updated_date: '2026-12-28T15:24:10Z'
field_updated_at:
  status: '2026-12-28T15:24:10.516Z'
  assignee: '2026-12-28T15:24:10.516Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-35
ordinal: 38000
workflow_history:
  - at: '2026-12-28T14:03:09Z'
    status: To Do
  - at: '2026-12-28T15:24:10Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the reviews of PR 31. None of it is a fault in what is written, only in what the owner reads.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chip revision that cannot be read is not called another revision
- [ ] #2 With nothing named in otadata, the question does not announce a change of what starts
- [ ] #3 If an addition was cut after its image was whole, and another image is given, the question says that a whole firmware goes that no backup has
- [ ] #4 After a cut in the last write, it says that the menu may show the firmwares by their own names until it is run again
<!-- AC:END -->
