---
id: ISW-95
title: Take the firmware out of a full package
status: To Do
assignee: []
created_date: '2026-12-29T22:09:52Z'
updated_date: '2026-12-29T22:11:07Z'
field_updated_at:
  content: '2026-12-29T22:11:07.107Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 81000
workflow_history:
  - at: '2026-12-29T22:09:54Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core/src/package.rs, for a file that holds a whole flash with a table. No image of a project is committed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The app is taken unchanged, and its own hash proves it (FR-019, principle I)
- [ ] #2 A package without a table, with an encrypted app, or with more than one that fits is refused with the reason
- [ ] #3 An app image and a backup are told apart from it
<!-- AC:END -->
