---
id: ISW-7
title: >-
  Start and update a released firmware under a self-built loader and the new
  table
status: To Do
assignee: []
created_date: '2026-12-27T22:53:54Z'
updated_date: '2026-12-28T23:32:09Z'
field_updated_at:
  content: '2026-12-28T23:32:09.443Z'
labels:
  - phase-1
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-5
  - ISW-6
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 7000
workflow_history:
  - at: '2026-12-27T22:53:56Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P2, the one the design stands on. On the reader, after P1 and with a yes: write a loader that starts the slot otadata names, and the table of plan.md. Start the released firmware, use it, let it sleep and wake, and update it by its own means. Result in docs/proofs/p2-loader.md. If it fails, the plan goes back to the maintainer (Principles I and II).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The released firmware starts, sleeps, wakes and keeps its settings and books
- [ ] #2 Its own update finishes and the new version starts
- [ ] #3 The reader is restored from the backup afterwards and starts
- [ ] #4 The note says what was seen, or what failed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-18: this is the next task that has a reader. With the owner's yes, run inkswitch check on it first, which only reads, and write down the fuse write-protect word at 0x6000702C. The test data has a made value for it (installer/core/tests/support/mod.rs).

From ISW-19: also read the fuse word at 0x60007030, whose value in the test data is made, and save the output of flash-id as test data with the MAC address replaced. Its format was only read from esptool's source.

From ISW-27: the restore at the end can also be tried in two parts, first the original loader and table alone, byte for byte, then the whole backup. That is the first proof on a reader for decision-7. It needs the owner's yes like the rest.

Seen since, outside this task: CrossInk 2.1.0 as released starts under our loader on the reader, and the restore of criterion 3 worked, both on 2026-12-29. CrossPoint there is a development build. Open: sleep and wake of a released firmware, and an update by its own means.
<!-- SECTION:NOTES:END -->
