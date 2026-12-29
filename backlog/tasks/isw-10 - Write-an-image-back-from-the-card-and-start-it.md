---
id: ISW-10
title: Write an image back from the card and start it
status: To Do
assignee: []
created_date: '2026-12-27T22:54:01Z'
updated_date: '2026-12-29T01:22:43Z'
field_updated_at:
  content: '2026-12-29T01:22:43.075Z'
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

From the review of ISW-47, to look at before the first try on a reader:
- card.c lets go of a hold on the card's power line and switches the card off at the end. A hosted firmware may have left that line in a state on purpose.
- Repeat the three rows of the table "What the owner finds after a cut" in docs/proofs/p4-write-back.md.
- Measure the time and the battery: ISW-17's row stays out of a release until they are known.

From the review of ISW-17, to find out first: what a write of some minutes does on a low battery. After the erase the slot is empty until the write ends, so a reader that goes off then has one firmware left, and the row is offered again. And the file is read whole three times on a card with one data line, while the screen stands still.
<!-- SECTION:NOTES:END -->
