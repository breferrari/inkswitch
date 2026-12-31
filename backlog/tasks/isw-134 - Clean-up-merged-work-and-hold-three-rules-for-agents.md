---
id: ISW-134
title: Clean up merged work, and hold three rules for agents
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T16:41:18Z'
updated_date: '2026-12-31T16:41:29Z'
field_updated_at:
  status: '2026-12-31T16:41:29.001Z'
  assignee: '2026-12-31T16:41:29.001Z'
labels: []
dependencies: []
ordinal: 113000
workflow_history:
  - at: '2026-12-31T16:41:20Z'
    status: To Do
  - at: '2026-12-31T16:41:29Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Merged worktrees stayed, 35 GB of them, because tools/clean-up keeps a folder with build output that it does not know, and nobody ran it after a merge. The maintainer asked for a rule on 2026-12-31, and for two more: the emulator answers first, and no notes that only say what was not tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/clean-up removes a merged worktree that has nothing but build output of the page, the emulator's scripts and the relay
- [ ] #2 AGENTS.md says to clean up after each merge, and that uncommitted changes and unmerged work stay
- [ ] #3 AGENTS.md says that the emulator answers what it can, and that the rest is one list for a reader
- [ ] #4 AGENTS.md says that no note only says what was not tried on a reader
<!-- AC:END -->
