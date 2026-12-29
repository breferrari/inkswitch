---
id: ISW-71
title: Refuse a stale build in the emulator's scripts
status: To Do
assignee: []
created_date: '2026-12-29T10:42:20Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 62000
workflow_history:
  - at: '2026-12-29T10:42:22Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The emulator's scripts take whatever is in the build folders. On 2026-12-29 the two test apps came from another worktree and were older than the tree. Three cases failed, which showed it. Had they passed, nothing would have told. ESP-IDF refuses to build in a folder that was configured for another tree, and leaves the old files there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Before its first case, each script compares what each image was built from with the sources of this tree, and stops with the command that builds it anew
- [ ] #2 It says which commit or sum of sources it ran on
- [ ] #3 A test copies a build from another tree and sees the refusal
<!-- AC:END -->
