---
id: ISW-25
title: Let clean-up remove worktrees that hold only build output
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T23:23:00Z'
updated_date: '2026-12-27T23:29:22Z'
field_updated_at:
  status: '2026-12-27T23:29:22.755Z'
  assignee: '2026-12-27T23:26:59.341Z'
  content: '2026-12-27T23:29:22.755Z'
labels: []
dependencies: []
ordinal: 25000
workflow_history:
  - at: '2026-12-27T23:23:02Z'
    status: To Do
  - at: '2026-12-27T23:26:59Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:29:22Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/clean-up refuses a merged worktree that holds common/build/ or installer/target/, because its list of ignored files to pass over names no build folder yet. It has to pass over what a build makes again, and still stop for any other ignored file. Reported while cleaning up after ISW-4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A merged worktree whose only ignored files are build output is removed
- [x] #2 A test covers it, and one shows that another ignored file still stops the clean-up
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The tests first, in tools/clean-up.test.mjs: a merged worktree with a file in each build folder is removed. One with a build folder and another ignored file is kept, and the message names only that other file. The first fails before the change.
2. In tools/clean-up, the list `spare` gets the build folders that .gitignore names, as whole lines of `git status --porcelain --ignored`. Nothing is spared by a pattern, so a folder with another name still stops the clean-up.
3. `node tools/clean-up.test.mjs`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The build folders of bootloader/, menu/, common/ and installer/ are spared by whole name. The new tests failed before the change and pass after it, 74 checks. A generated sdkconfig still stops the clean-up on purpose, because it may hold a setting made by hand.
<!-- SECTION:NOTES:END -->
