---
id: ISW-7
title: >-
  Start and update a released firmware under a self-built loader and the new
  table
status: To Do
assignee: []
created_date: '2026-12-27T22:53:54Z'
updated_date: '2026-12-27T23:55:50Z'
field_updated_at:
  content: '2026-12-27T23:55:50.671Z'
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
<!-- SECTION:NOTES:END -->
