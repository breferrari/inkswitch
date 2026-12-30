---
id: ISW-93
title: Set up both slots with one list of writes
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:46Z'
updated_date: '2026-12-30T01:00:52Z'
field_updated_at:
  content: '2026-12-29T22:18:18.393Z'
  status: '2026-12-30T01:00:52.148Z'
  assignee: '2026-12-30T01:00:52.148Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-84
  - ISW-87
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 79000
workflow_history:
  - at: '2026-12-29T22:09:48Z'
    status: To Do
  - at: '2026-12-30T01:00:52Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core/src/setup.rs, by decision-20 and "The list for both slots" in plan.md. The choice is Choice for a slot in specs/002-web-installer/data-model.md. install and add become cases of the list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each pair of keep and new, with the first and with the second slot running before, gives a list after whose every write something whole starts, but for the loader and the table (FR-011, principle II)
- [ ] #2 install and add write the same bytes as before
- [ ] #3 A firmware that is too long, on trial, or an undone update is refused as an anchor
- [ ] #4 A firmware in `not_seen_to_work` is not kept and not named to start (FR-021)
- [ ] #5 nvs and littlefs stay as they are (FR-013)
- [ ] #6 A script in tests/emulator starts the reader after each write and after a cut inside it
- [ ] #7 The list says from which write on the reader depends on a firmware that never started on it, and that a kept older version is the anchor for a while, with settings that a newer one wrote
<!-- AC:END -->
