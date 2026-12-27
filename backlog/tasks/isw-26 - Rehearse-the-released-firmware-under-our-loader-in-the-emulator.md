---
id: ISW-26
title: Rehearse the released firmware under our loader in the emulator
status: To Do
assignee: []
created_date: '2026-12-27T23:32:30Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies:
  - ISW-5
references:
  - specs/001-boot-menu/plan.md
ordinal: 25000
workflow_history:
  - at: '2026-12-27T23:32:32Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Before ISW-7 writes to a reader: start CrossPoint from a private flash backup under inkswitch's loader and the table of plan.md, in the emulator of docs/proofs/p6-emulator.md. It runs on a computer only and never in CI. The image stays outside every repository, because it holds saved networks, and the emulator gets no network device. Nobody runs it before the maintainer said yes to it themselves. It does not replace ISW-7: an emulator shows how code behaves, not how a reader does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer said yes to running their backup in the emulator
- [ ] #2 The released firmware starts, sleeps and wakes under our loader and the new table, or the note says what failed
- [ ] #3 A note in docs/proofs/ says what was seen, without anything private from the image
<!-- AC:END -->
