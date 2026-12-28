---
id: ISW-10
title: Write an image back from the card and start it
status: To Do
assignee: []
created_date: '2026-12-27T22:54:01Z'
updated_date: '2026-12-28T20:07:31Z'
field_updated_at:
  content: '2026-12-28T20:07:31.165Z'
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
ordinal: 10000
workflow_history:
  - at: '2026-12-27T22:54:03Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P4. A test app in the factory partition reads a released image from /inkswitch/ on the card, writes it into a slot, and the loader starts it. Result in docs/proofs/p4-write-back.md: time, battery, and what happens when power is cut halfway (Principle IV).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The written slot equals the file, and the firmware starts
- [ ] #2 After a cut halfway, the reader still reaches the menu app and can write again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The part that needs no reader is ISW-47: reading the card, the check, the order of the writes, and a cut at each of them. This task tries it on a reader.
<!-- SECTION:NOTES:END -->
