---
id: ISW-62
title: Learn from Launcher how it keeps several firmwares
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:43Z'
updated_date: '2026-12-29T01:02:19Z'
field_updated_at:
  status: '2026-12-29T01:02:19.254Z'
  assignee: '2026-12-29T01:02:19.254Z'
labels: []
dependencies: []
ordinal: 55000
workflow_history:
  - at: '2026-12-28T23:30:48Z'
    status: To Do
  - at: '2026-12-29T01:02:19Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Launcher (github.com/bmorcelli/Launcher) keeps more than one firmware in flash, has a beta for the X4 Pro and can stay out of a wake from deep sleep. It is an app that changes the partition table, not a loader. Read in source what happens there when a firmware updates itself, and how it moves partitions safely. Facts with sources only: what we take from it is a decision.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A note in docs/research says how it handles an update, a wake and a cut in a move, with a source for each
<!-- AC:END -->
