---
id: ISW-9
title: Find what each reset reports and whether a gesture can be read at a wake
status: To Do
assignee: []
created_date: '2026-12-27T22:53:59Z'
updated_date: '2026-12-27T23:36:57Z'
field_updated_at:
  content: '2026-12-27T23:36:57.789Z'
labels:
  - phase-1
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-7
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 9000
workflow_history:
  - at: '2026-12-27T22:54:01Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P5. A test loader that logs the reset reason, the levels of Right and Power, and the time since reset, for: Power on a sleeping reader, the Reset button, a forced power-off and on, a restart after an update. Try Power held long and Right alone. Measure what the check adds to a start. Result in docs/proofs/p5-resets.md, and the gesture or none in profiles/xteink-x4-pro.toml (FR-001 to FR-003).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The note lists the reset reason for each way of starting
- [ ] #2 It says for each candidate gesture whether it can be read at a wake, and what it costs in milliseconds
- [ ] #3 The profile names the gesture, or says there is none
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-5: the chip gives reset reason 1 to a power-on, a brownout and the super watchdog. Look at what a nearly empty battery does on the reader.
<!-- SECTION:NOTES:END -->
