---
id: ISW-2
title: Shape the boot menu
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:03:52Z'
updated_date: '2026-12-27T22:55:04Z'
field_updated_at:
  status: '2026-12-27T22:55:04.256Z'
  assignee: '2026-12-27T22:08:47.383Z'
  content: '2026-12-27T22:55:04.256Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-1
  - decision-2
  - decision-3
ordinal: 2000
workflow_history:
  - at: '2026-12-27T22:03:52Z'
    status: To Do
  - at: '2026-12-27T22:08:47Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T22:10:00Z'
    checked: {ac: [1]}
  - at: '2026-12-27T22:55:04Z'
    from: In Progress
    status: Done
    checked: {ac: [2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: keep a reader firmware and a second firmware on one X4 Pro, choose at start, with both firmwares as released, and survive their updates. Starts from the two research notes the README links.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer approved the spec
- [x] #2 The maintainer approved the plan
- [x] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec approved 2026-12-27: the maintainer left review and approval of the spec to the builder ('review, adjust, approve and go ahead').

Plan approved 2026-12-27 with the maintainer's answers: update then restore from the card, the boot menu opens after a reset, Python on esptool first and a web installer as the next feature (ISW-23), emulator first then the reader.
<!-- SECTION:NOTES:END -->
