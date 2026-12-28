---
id: ISW-27
title: Settle how firmwares are named and how inkswitch is removed
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T08:33:59Z'
updated_date: '2026-12-28T08:35:53Z'
field_updated_at:
  status: '2026-12-28T08:35:53.900Z'
  assignee: '2026-12-28T08:34:36.271Z'
  content: '2026-12-28T08:35:53.901Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/contracts/installer-cli.md
decisions:
  - decision-6
  - decision-7
ordinal: 26000
workflow_history:
  - at: '2026-12-28T08:34:01Z'
    status: To Do
  - at: '2026-12-28T08:34:36Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T08:35:53Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two questions held up ISW-16 and ISW-21: what the boot menu shows for a firmware that does not name itself, and how inkswitch is removed without the full backup from the install. The maintainer chose on 2026-12-28. This brings the choices into the spec, the plan, the data model, the contract and the tasks. It changes no code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The spec, the plan, the data model and the contract say where a name and a version come from, and how remove works without the full backup
- [x] #2 Both choices are recorded as accepted decisions
- [x] #3 The tasks they touch, ISW-7, ISW-14, ISW-16, ISW-20, ISW-21 and ISW-26, say what follows for them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Spec: FR-003, FR-015, story 3 and the hosted firmware entity. 2. Plan, data model, contract: where name and version come from, the originals file, the order of writes of remove, and that install moves a firmware out of the shipped second slot. 3. Two decisions, the first from the answer to ISW-16 Q1. 4. Notes and criteria on ISW-7, 14, 16, 20, 21 and 26. The maintainer said yes to these choices on 2026-12-28.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The spec (FR-003, FR-015, new FR-020), the plan, the data model and the contract have both choices. decision-6 and decision-7 are accepted, on the maintainer's yes of 2026-12-28. ISW-7, 14, 16, 20, 21 and 26 say what follows. No code changed, and nothing of this was tried on a reader.
<!-- SECTION:FINAL_SUMMARY:END -->
