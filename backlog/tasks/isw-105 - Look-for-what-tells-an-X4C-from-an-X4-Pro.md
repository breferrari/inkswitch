---
id: ISW-105
title: Look for what tells an X4C from an X4 Pro
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:18:26Z'
updated_date: '2026-12-30T03:47:55Z'
field_updated_at:
  status: '2026-12-30T03:47:55.702Z'
  assignee: '2026-12-30T03:30:40.757Z'
  content: '2026-12-30T03:47:55.702Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 91000
workflow_history:
  - at: '2026-12-29T22:18:28Z'
    status: To Do
  - at: '2026-12-30T03:30:40Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T03:47:55Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read-only research for plan.md, "Connect": something that a page can read and that differs, such as the maker's device type in the flash or the levels of the chip's pins. A note in docs/research with a source for each claim. It decides nothing. It is checked against the model question of the page, which stays until something better was seen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The note says what was looked at, what differs by its source, and what only a reader can show
- [x] #2 If something was found, a task says how the page uses it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Read the sources and the firmwares of both models, compare, write the note, make the task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The note is docs/research/2026-12-30-x4c-and-x4-pro.md. The mark in the firmware was found, and a task says how the page uses it.
<!-- SECTION:NOTES:END -->
