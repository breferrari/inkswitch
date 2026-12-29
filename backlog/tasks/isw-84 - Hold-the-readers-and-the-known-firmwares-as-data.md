---
id: ISW-84
title: Hold the readers and the known firmwares as data
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:03Z'
updated_date: '2026-12-29T22:30:49Z'
field_updated_at:
  content: '2026-12-29T22:18:14.691Z'
  status: '2026-12-29T22:30:49.312Z'
  assignee: '2026-12-29T22:30:49.312Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
profiles/models.toml and profiles/releases.toml, read and checked in installer/core. The fields and their limits are in specs/002-web-installer/data-model.md: Model.brand, Model.profile, Model.why_not, Model.mixed_up_with, Model.never, Known firmware.name, Known firmware.files, Known firmware.seen, Known firmware.not_seen_to_work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both files are read in Rust, and each limit of the data model has a test that breaks it
- [ ] #2 Each profile that a model names exists, and a profile for a model with `never` is refused
- [ ] #3 What works comes first, then A to Z, for brands and models (FR-027)
- [ ] #4 A new firmware, or a model whose chip and panel are supported, needs no change to the logic (SC-005, principle V)
- [ ] #5 `seen` tells a reader from the emulator, and holds what was seen until now (FR-020, principle VI)
- [ ] #6 What the update of the stock firmware does to the other slot says "not known" until it was seen
<!-- AC:END -->
