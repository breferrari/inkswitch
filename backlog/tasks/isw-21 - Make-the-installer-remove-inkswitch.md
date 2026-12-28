---
id: ISW-21
title: Make the installer remove inkswitch
status: To Do
assignee: []
created_date: '2026-12-27T22:54:28Z'
updated_date: '2026-12-28T12:20:43Z'
field_updated_at:
  content: '2026-12-28T12:20:43.398Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-20
  - ISW-38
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
installer/core and installer/cli: 'remove', as the contract and plan.md have it. The list of writes comes from the core (FR-015, FR-020). restore is ISW-38.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After remove, the kept firmware starts and its own update works
- [ ] #2 On a reader, after remove the loader and the table equal the originals byte for byte
- [ ] #3 In the emulator, each cut between two steps of remove, and inside the copy, leaves a firmware that starts, for each slot kept and each slot chosen before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-27: remove is offered only after both new criteria are met. What is left at the shipped place of the second slot, 0x7F0000, must not look like an image. A failed write is never tried again by itself.

From the review of ISW-27: the start of 0x7F0000 is inside our second slot, so it is wiped only after otadata and the record name the first slot, and before the table is written.

From ISW-33: remove also clears the start of our second slot, 0x7D0000. What is left of an app there makes install refuse the next backup, because it looks like an install that was cut.

Split on 2026-12-28: restore is ISW-38, with what was criterion 1 here.
<!-- SECTION:NOTES:END -->
