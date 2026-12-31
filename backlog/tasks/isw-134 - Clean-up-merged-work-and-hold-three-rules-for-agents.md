---
id: ISW-134
title: Clean up merged work, and hold three rules for agents
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T16:41:18Z'
updated_date: '2026-12-31T16:42:33Z'
field_updated_at:
  status: '2026-12-31T16:42:33.473Z'
  assignee: '2026-12-31T16:41:29.001Z'
  content: '2026-12-31T16:42:33.474Z'
labels: []
dependencies: []
ordinal: 113000
workflow_history:
  - at: '2026-12-31T16:41:20Z'
    status: To Do
  - at: '2026-12-31T16:41:29Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T16:42:33Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Merged worktrees stayed, 35 GB of them, because tools/clean-up keeps a folder with build output that it does not know, and nobody ran it after a merge. The maintainer asked for a rule on 2026-12-31, and for two more: the emulator answers first, and no notes that only say what was not tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/clean-up removes a merged worktree that has nothing but build output of the page, the emulator's scripts and the relay
- [x] #2 AGENTS.md says to clean up after each merge, and that uncommitted changes and unmerged work stay
- [x] #3 AGENTS.md says that the emulator answers what it can, and that the rest is one list for a reader
- [x] #4 AGENTS.md says that no note only says what was not tried on a reader
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The first criterion is held by the test of the tool, 92 checks. Each folder kept until now had the build output of the page in it.
<!-- SECTION:NOTES:END -->
