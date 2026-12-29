---
id: ISW-95
title: Take the firmware out of a full package
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:52Z'
updated_date: '2026-12-29T22:47:22Z'
field_updated_at:
  status: '2026-12-29T22:47:22.565Z'
  assignee: '2026-12-29T22:45:02.552Z'
  content: '2026-12-29T22:47:22.565Z'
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
  - at: '2026-12-29T22:45:02Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T22:47:22Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core/src/package.rs, for a file that holds a whole flash with a table. No image of a project is committed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The app is taken unchanged, and its own hash proves it (FR-019, principle I)
- [x] #2 A package without a table, with an encrypted app, or with more than one that fits is refused with the reason
- [x] #3 An app image and a backup are told apart from it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
installer/core/src/package.rs: read the table at its place, look at each place for a firmware, and give back the one image whose own hash fits, as a part of the file. Refuse the rest, each with its reason. Tests on made files. The real package is tried outside the repository.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
installer/core/tests/package.rs has a case for each. Xteink's package 26102901 was tried once, outside the repository: what is taken is byte for byte the app that was written to a reader on 2026-12-29.
<!-- SECTION:NOTES:END -->
