---
id: ISW-1
title: Write the constitution
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:03:51Z'
updated_date: '2026-12-27T22:08:20Z'
field_updated_at:
  status: '2026-12-27T22:08:20.092Z'
  assignee: '2026-12-27T22:07:01.053Z'
  content: '2026-12-27T22:08:20.092Z'
labels: []
dependencies: []
ordinal: 1000
workflow_history:
  - at: '2026-12-27T22:03:51Z'
    status: To Do
  - at: '2026-12-27T22:07:01Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T22:08:20Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The principles are the maintainer's. Until they are written, .specify/memory/constitution.md is the blank template and the steps that check against it have nothing to check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer approved the principles
- [x] #2 .specify/memory/constitution.md holds them, with a version and a date
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Draft the principles from what the maintainer already decided, and show them.
2. After the maintainer's yes or changes, write them with /speckit-constitution into .specify/memory/constitution.md, version 1.0.0, with the date.
3. Bring AGENTS.md in line: the rule about writing to a reader points at its principle.
4. Tick the criteria and open the pull request.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The maintainer approved the six drafted principles on 2026-12-27 and left review and adjustment to the builder. Added in review: principle VII (small, and one job), the bans of principle II spelled out (no eFuse, no secure boot, no flash encryption, download mode stays open), and the MIT licence.
<!-- SECTION:NOTES:END -->
