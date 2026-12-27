---
id: ISW-16
title: Draw the boot menu and let the owner choose
status: To Do
assignee: []
created_date: '2026-12-27T22:54:16Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.289Z'
labels:
  - phase-3
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-14
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 16000
workflow_history:
  - at: '2026-12-27T22:54:18Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: lists the slots by name and version, marks the chosen one, works with the buttons alone, starts the chosen one after a timeout, and has the setting Remember or Always ask. Writes the record and otadata, then restarts (FR-003 to FR-005).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, choosing the other firmware starts it, and it starts again at the next wake
- [ ] #2 The image fits its partition, checked in CI
- [ ] #3 On a reader, twenty switches leave both firmwares and the card as they were, written down
<!-- AC:END -->
