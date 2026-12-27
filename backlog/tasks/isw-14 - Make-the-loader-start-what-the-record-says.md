---
id: ISW-14
title: Make the loader start what the record says
status: To Do
assignee: []
created_date: '2026-12-27T22:54:11Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.176Z'
labels:
  - phase-2
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-9
  - ISW-12
  - ISW-13
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 14000
workflow_history:
  - at: '2026-12-27T22:54:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: the override of the main component. Reads reset reason, record and otadata, and starts a slot or the menu app, as 'What happens at a start' in plan.md has it, cases 2 and 3. Fits 32 KB. No display, card or network (Principle VII, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, a wake starts the chosen slot and a reset starts the menu app
- [ ] #2 The image is under 32 KB, checked in CI
- [ ] #3 On a reader, twenty starts add no more than the plan's number, written down
<!-- AC:END -->
