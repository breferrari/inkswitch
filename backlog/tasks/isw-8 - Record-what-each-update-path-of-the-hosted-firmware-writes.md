---
id: ISW-8
title: Record what each update path of the hosted firmware writes
status: To Do
assignee: []
created_date: '2026-12-27T22:53:57Z'
updated_date: '2026-12-28T14:25:25Z'
field_updated_at:
  content: '2026-12-28T14:25:25.140Z'
labels:
  - phase-1
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-7
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 8000
workflow_history:
  - at: '2026-12-27T22:53:58Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P3. With the loader of P2 on the reader: before and after an update over Wi-Fi and one from the card, read the flash and compare. Which slot, what in otadata, anything outside its partitions. Result in docs/updates/, one file per firmware (FR-014, Principle IV).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For each update path the note lists every range of flash that changed
- [ ] #2 It says whether anything outside the firmware's own partitions and otadata was written
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From inkslate's review of ISW-26, read in CrossPoint's main branch: Power held together with Down at a wake enters a recovery mode, whose comment speaks of a second app slot to flash into. What it writes was not read. Under inkswitch that slot is the other firmware.
<!-- SECTION:NOTES:END -->
