---
id: ISW-15
title: Make the loader notice an update and count failed starts
status: To Do
assignee: []
created_date: '2026-12-27T22:54:13Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.231Z'
labels:
  - phase-2
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-14
  - ISW-8
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 15000
workflow_history:
  - at: '2026-12-27T22:54:15Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: cases 4 and 5 of plan.md. otadata or an image differs from the record: start what otadata names, and note that the layout changed. Three failed starts in a row: the menu app (FR-006, FR-014).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, after a simulated update the next reset opens the menu app with the layout marked changed
- [ ] #2 An app that never confirms leads to the menu app at the fourth start
<!-- AC:END -->
