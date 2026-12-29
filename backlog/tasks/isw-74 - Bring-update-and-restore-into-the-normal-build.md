---
id: ISW-74
title: Bring update and restore into the normal build
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T13:29:32Z'
updated_date: '2026-12-29T13:29:46Z'
field_updated_at:
  status: '2026-12-29T13:29:46.882Z'
  assignee: '2026-12-29T13:29:46.882Z'
  content: '2026-12-29T13:29:46.882Z'
labels: []
dependencies: []
ordinal: 64000
workflow_history:
  - at: '2026-12-29T13:29:34Z'
    status: To Do
  - at: '2026-12-29T13:29:46Z'
    from: To Do
    status: In Progress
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. lib.rs: update, and restore without --other-reader, are always compiled. The feature install keeps install, add, remove and --other-reader. The usage has the two in the normal build. 2. write/: the modules of the other three behind the feature, the shared parts in both. 3. tests: update.rs and restore.rs run without the feature, their cases of --other-reader with it. check.rs: the normal build refuses the other four and names none. 4. esptool's write-flash is in both builds, as the test of the commands that this program may start says. 5. Text of update and restore, contract, AGENTS.md, CONTRIBUTING.md. The README is not touched.
<!-- SECTION:PLAN:END -->
