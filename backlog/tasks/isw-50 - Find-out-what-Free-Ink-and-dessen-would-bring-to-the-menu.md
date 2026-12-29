---
id: ISW-50
title: Find out what Free-Ink and dessen would bring to the menu
status: Done
assignee: []
created_date: '2026-12-28T22:11:52Z'
updated_date: '2026-12-28T22:12:14Z'
field_updated_at:
  status: '2026-12-28T22:12:14.495Z'
  content: '2026-12-28T22:12:14.495Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/plan.md
ordinal: 45000
workflow_history:
  - at: '2026-12-28T22:11:57Z'
    status: To Do
  - at: '2026-12-28T22:12:14Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked by the maintainer: should the menu app use freeink-sdk as a library, and has dessen a place in inkswitch? The answer is a research note. It decides nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A note in docs/research says what each covers, what it costs in flash, measured, and what it needs
- [x] #2 The note lists the ways to use them, with what each changes
- [x] #3 The note says what it could not verify
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
docs/research/2026-12-28-freeink-and-dessen.md. The size with freeink-sdk's display was measured in a throwaway build, which was never started. Which way to go is the maintainer's decision, and so is the size of the menu's partition.
<!-- SECTION:NOTES:END -->
