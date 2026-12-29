---
id: ISW-84
title: Hold the readers and the known firmwares as data
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:03Z'
updated_date: '2026-12-29T22:42:15Z'
field_updated_at:
  status: '2026-12-29T22:42:15.136Z'
  assignee: '2026-12-29T22:30:49.312Z'
  content: '2026-12-29T22:42:15.136Z'
labels:
  - phase-1
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 70000
workflow_history:
  - at: '2026-12-29T22:09:06Z'
    status: To Do
  - at: '2026-12-29T22:30:49Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T22:42:15Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
profiles/models.toml and profiles/releases.toml, read and checked in installer/core. The fields and their limits are in specs/002-web-installer/data-model.md: Model.brand, Model.profile, Model.why_not, Model.mixed_up_with, Model.never, Known firmware.name, Known firmware.files, Known firmware.seen, Known firmware.not_seen_to_work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both files are read in Rust, and each limit of the data model has a test that breaks it
- [x] #2 Each profile that a model names exists, and a profile for a model with `never` is refused
- [x] #3 What works comes first, then A to Z, for brands and models (FR-027)
- [x] #4 A new firmware, or a model whose chip and panel are supported, needs no change to the logic (SC-005, principle V)
- [x] #5 `seen` tells a reader from the emulator, and holds what was seen until now (FR-020, principle VI)
- [x] #6 What the update of the stock firmware does to the other slot says "not known" until it was seen
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. profiles/models.toml and profiles/releases.toml, filled from research.md and the proofs. What is not known is left out or says so. 2. installer/core/src/models.rs and releases.rs read and check them, each limit of data-model.md with a test that breaks it. The order comes from the code: what works, then A to Z. 3. The command line's build.rs is untouched: nothing reads the data yet but the tests. 4. A test holds that no source file of the logic names a brand, a model or a firmware.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
installer/core/tests/data.rs has a case that breaks each limit, and the order. seen has what the proofs hold: CrossPoint 2.1.0 and Licorice in the emulator, a CrossPoint build and CrossInk 2.1.0 on a reader. Nothing reads the data yet but the tests: the page does, from ISW-88 on.
<!-- SECTION:NOTES:END -->
