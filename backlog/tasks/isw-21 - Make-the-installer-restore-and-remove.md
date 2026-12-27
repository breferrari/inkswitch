---
id: ISW-21
title: Make the installer restore and remove
status: To Do
assignee: []
created_date: '2026-12-27T22:54:28Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.587Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-20
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 21000
workflow_history:
  - at: '2026-12-27T22:54:30Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/: 'restore' and 'remove --keep', as the contract has them (FR-011, FR-015).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a reader, after restore a new backup equals the old one
- [ ] #2 After remove, the kept firmware starts and its own update works
<!-- AC:END -->
