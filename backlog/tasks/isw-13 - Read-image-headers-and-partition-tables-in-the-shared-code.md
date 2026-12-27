---
id: ISW-13
title: Read image headers and partition tables in the shared code
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:08Z'
updated_date: '2026-12-27T23:37:41Z'
field_updated_at:
  content: '2026-12-27T22:55:03.120Z'
  status: '2026-12-27T23:37:41.374Z'
  assignee: '2026-12-27T23:37:41.374Z'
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
ordinal: 13000
workflow_history:
  - at: '2026-12-27T22:54:10Z'
    status: To Do
  - at: '2026-12-27T23:37:41Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In common/: name, version and SHA-256 of an app image, and a partition table, from bytes. Tests with the headers of released images as data, not the images. No firmware name in the logic (FR-003, FR-017, Principle V).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tests read the name and version from the headers of two different released firmwares
- [ ] #2 No model or firmware is named outside profiles/ and the test data
<!-- AC:END -->
