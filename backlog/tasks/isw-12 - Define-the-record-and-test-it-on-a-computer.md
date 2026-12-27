---
id: ISW-12
title: Define the record and test it on a computer
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:06Z'
updated_date: '2026-12-27T23:26:51Z'
field_updated_at:
  content: '2026-12-27T22:55:03.067Z'
  status: '2026-12-27T23:26:51.124Z'
  assignee: '2026-12-27T23:26:51.124Z'
labels:
  - phase-2
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-4
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 12000
workflow_history:
  - at: '2026-12-27T22:54:08Z'
    status: To Do
  - at: '2026-12-27T23:26:51Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In common/: the record of data-model.md, two copies, the newer valid one counts, a write goes to the other. Tests for a cut write, a bad crc, a later version (FR-005, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test shows that a write cut at any byte leaves the older record readable
- [ ] #2 The format is one definition used by the loader and the menu app
<!-- AC:END -->
