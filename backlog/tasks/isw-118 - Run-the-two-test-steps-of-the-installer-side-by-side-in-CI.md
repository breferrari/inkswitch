---
id: ISW-118
title: Run the two test steps of the installer side by side in CI
status: To Do
assignee: []
created_date: '2026-12-30T13:26:21Z'
labels: []
dependencies: []
ordinal: 102000
workflow_history:
  - at: '2026-12-30T13:26:23Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On macOS the installer job takes about 18 minutes, and every merge waits for it. Two steps are nearly all of it: cargo test --workspace, and then the tests again with all features. In one run they took 220 and 280 seconds on Ubuntu, and 424 and 580 on macOS.

Main requires the checks by the names 'installer (ubuntu-latest)' and 'installer (macos-latest)'. New names need a change of that setting, which is the maintainer's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The two steps run at the same time on each system, and none of today's tests is left out
- [ ] #2 What main requires still holds a merge back when either of them fails
- [ ] #3 The times before and after are on the task
<!-- AC:END -->
