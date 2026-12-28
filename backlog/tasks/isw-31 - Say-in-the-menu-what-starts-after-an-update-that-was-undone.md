---
id: ISW-31
title: Say in the menu what starts after an update that was undone
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T10:17:27Z'
updated_date: '2026-12-28T11:35:51Z'
field_updated_at:
  status: '2026-12-28T11:35:51.639Z'
  assignee: '2026-12-28T11:35:51.639Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 29000
workflow_history:
  - at: '2026-12-28T10:17:29Z'
    status: To Do
  - at: '2026-12-28T11:35:51Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the review of ISW-15. The menu says that an update did not say it works, but not which firmware starts now. And if the undone update was the only entry in otadata, the menu says that there is nothing to start, while both slots may hold good images.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After an update that is not confirmed, the menu names the firmware that starts without a key
- [ ] #2 With no valid entry in otadata and a good image in a slot, the menu does not say that there is nothing to start
- [ ] #3 The emulator has a case for both
<!-- AC:END -->
