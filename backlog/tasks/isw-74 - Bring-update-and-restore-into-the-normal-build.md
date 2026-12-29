---
id: ISW-74
title: Bring update and restore into the normal build
status: To Do
assignee: []
created_date: '2026-12-29T13:29:32Z'
labels: []
dependencies: []
ordinal: 64000
workflow_history:
  - at: '2026-12-29T13:29:34Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both worked on a reader. The maintainer said yes to both on 2026-12-29. update names restore as the way back, and principle II wants that way tried before the write is offered. restore --other-reader, install, add and remove were not tried, or not decided, and stay behind the feature install.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The normal build has update, and restore to the reader that the backup is from, in its usage too
- [ ] #2 The normal build refuses install, add, remove and restore --other-reader, and names none of them
- [ ] #3 The text of update and restore says what was tried on a reader and what was not
- [ ] #4 The contract, AGENTS.md and CONTRIBUTING.md say which commands the normal build has
<!-- AC:END -->
