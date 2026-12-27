---
id: ISW-5
title: Start a self-built loader with two apps in an emulator
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:53:50Z'
updated_date: '2026-12-27T23:24:33Z'
field_updated_at:
  content: '2026-12-27T22:55:02.654Z'
  status: '2026-12-27T23:24:33.374Z'
  assignee: '2026-12-27T23:24:33.374Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies:
  - ISW-4
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 5000
workflow_history:
  - at: '2026-12-27T22:53:51Z'
    status: To Do
  - at: '2026-12-27T23:24:33Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P6. Build a full 16 MB image with the layout of plan.md, a loader that starts a fixed slot, and two different apps, and start it in an emulator that takes a full image. Write the result to docs/proofs/p6-emulator.md: which emulator, what it showed, what it cannot show.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both apps start, each from its slot, in the emulator
- [ ] #2 A reset and a wake from sleep are told apart in the emulator, or the note says it cannot show that
- [ ] #3 docs/proofs/p6-emulator.md says what was run and seen
<!-- AC:END -->
