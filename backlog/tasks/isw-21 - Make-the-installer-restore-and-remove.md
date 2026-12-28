---
id: ISW-21
title: Make the installer restore and remove
status: To Do
assignee: []
created_date: '2026-12-27T22:54:28Z'
updated_date: '2026-12-28T10:45:25Z'
field_updated_at:
  content: '2026-12-28T10:45:25.467Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-20
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
  - decision-7
ordinal: 21000
workflow_history:
  - at: '2026-12-27T22:54:30Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'restore' and 'remove', as the contract and plan.md have them. The list of writes comes from the core (FR-011, FR-015, FR-020).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a reader, after restore a new backup equals the old one
- [ ] #2 After remove, the kept firmware starts and its own update works
- [ ] #3 On a reader, after remove the loader and the table equal the originals byte for byte
- [ ] #4 In the emulator, each cut between two steps of remove, and inside the copy, leaves a firmware that starts, for each slot kept and each slot chosen before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-27: remove is offered only after both new criteria are met. What is left at the shipped place of the second slot, 0x7F0000, must not look like an image. A failed write is never tried again by itself.

From the review of ISW-27: the start of 0x7F0000 is inside our second slot, so it is wiped only after otadata and the record name the first slot, and before the table is written.

From ISW-33: remove also clears the start of our second slot, 0x7D0000. What is left of an app there makes install refuse the next backup, because it looks like an install that was cut.
<!-- SECTION:NOTES:END -->
