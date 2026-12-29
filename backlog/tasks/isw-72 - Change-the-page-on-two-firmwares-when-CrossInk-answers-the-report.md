---
id: ISW-72
title: Change the page on two firmwares when CrossInk answers the report
status: To Do
assignee: []
created_date: '2026-12-29T11:20:53Z'
labels:
  - waits
milestone: 001-boot-menu
dependencies: []
ordinal: 60000
workflow_history:
  - at: '2026-12-29T11:20:55Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for an answer or a release at https://github.com/uxjulia/CrossInk/issues/1077. docs/two-firmwares-one-card.md says that CrossPoint reads a wrong password once CrossInk has opened a list, and what an owner does about it. When CrossInk changes that, the page has to say from which version it holds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The row on passwords and the advice above it name the version from which it is mended, or say what CrossInk answered
- [ ] #2 The steps of the proof were tried again with that version
<!-- AC:END -->
