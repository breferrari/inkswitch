---
id: ISW-15
title: Make the loader notice an update and count failed starts
status: To Do
assignee: []
created_date: '2026-12-27T22:54:13Z'
updated_date: '2026-12-27T23:32:34Z'
field_updated_at:
  content: '2026-12-27T23:32:34.148Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-5 and the review of ISW-12: the loader does not write the record on a wake, or a sector wears with every sleep. ESP-IDF's own fallback starts another slot without telling anybody, so our rules come before it (docs/proofs/p6-emulator.md).
<!-- SECTION:NOTES:END -->
