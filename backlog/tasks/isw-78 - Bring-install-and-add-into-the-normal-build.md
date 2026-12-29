---
id: ISW-78
title: Bring install and add into the normal build
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T15:26:46Z'
updated_date: '2026-12-29T15:27:10Z'
field_updated_at:
  status: '2026-12-29T15:27:10.130Z'
  assignee: '2026-12-29T15:27:10.130Z'
  content: '2026-12-29T15:27:10.130Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 66000
workflow_history:
  - at: '2026-12-29T15:26:48Z'
    status: To Do
  - at: '2026-12-29T15:27:10Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both worked on the maintainer's reader on 2026-12-29, with two released firmwares, and so did the way back, restore. Until now only a build with a switch had them, so nobody could set up two firmwares with the normal one. The maintainer said yes on 2026-12-29. remove and restore --other-reader were never on a reader and stay out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The normal build offers install and add, and its help shows them
- [ ] #2 remove and restore --other-reader are refused before a file or a reader is looked at
- [ ] #3 What the commands, the contract and the documents say of a try on a reader is true
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rename the build's feature from install to untried: it holds remove and restore --other-reader. 2. Take install and add out of it, in the program, its help and its tests. 3. The test of what the normal build offers has the two that stay out. 4. Correct what the texts, the contract, CONTRIBUTING, AGENTS and the README say. 5. Nothing about what a command does changes.
<!-- SECTION:PLAN:END -->
