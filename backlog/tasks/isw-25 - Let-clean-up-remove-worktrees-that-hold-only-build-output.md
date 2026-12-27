---
id: ISW-25
title: Let clean-up remove worktrees that hold only build output
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T23:23:00Z'
updated_date: '2026-12-27T23:26:59Z'
field_updated_at:
  status: '2026-12-27T23:26:59.341Z'
  assignee: '2026-12-27T23:26:59.341Z'
labels: []
dependencies: []
ordinal: 25000
workflow_history:
  - at: '2026-12-27T23:23:02Z'
    status: To Do
  - at: '2026-12-27T23:26:59Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/clean-up refuses a merged worktree that holds common/build/ or installer/target/, because its list of ignored files to pass over names no build folder yet. It has to pass over what a build makes again, and still stop for any other ignored file. Reported while cleaning up after ISW-4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A merged worktree whose only ignored files are build output is removed
- [ ] #2 A test covers it, and one shows that another ignored file still stops the clean-up
<!-- AC:END -->
