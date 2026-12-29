---
id: ISW-74
title: Bring update and restore into the normal build
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T13:29:32Z'
updated_date: '2026-12-29T13:55:26Z'
field_updated_at:
  status: '2026-12-29T13:41:34.992Z'
  assignee: '2026-12-29T13:29:46.882Z'
  content: '2026-12-29T13:55:26.649Z'
labels: []
dependencies: []
ordinal: 64000
workflow_history:
  - at: '2026-12-29T13:29:34Z'
    status: To Do
  - at: '2026-12-29T13:29:46Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T13:41:34Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
  - at: '2026-12-29T13:55:26Z'
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both worked on a reader. The maintainer said yes to both on 2026-12-29. update names restore as the way back, and principle II wants that way tried before the write is offered. restore --other-reader, install, add and remove were not tried, or not decided, and stay behind the feature install.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The normal build has update, and restore to the reader that the backup is from, in its usage too
- [x] #2 The text of update and restore says what was tried on a reader and what was not
- [x] #3 The contract, AGENTS.md and CONTRIBUTING.md say which commands the normal build has
- [x] #4 The normal build refuses install, add, remove and restore --other-reader before it looks at a file or a reader, and says that the command is not in it yet. Its usage names none of them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. lib.rs: update, and restore without --other-reader, are always compiled. The feature install keeps install, add, remove and --other-reader. The usage has the two in the normal build. 2. write/: the modules of the other three behind the feature, the shared parts in both. 3. tests: update.rs and restore.rs run without the feature, their cases of --other-reader with it. check.rs: the normal build refuses the other four and names none. 4. esptool's write-flash is in both builds, as the test of the commands that this program may start says. 5. Text of update and restore, contract, AGENTS.md, CONTRIBUTING.md. The README is not touched.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The maintainer's yes, 2026-12-29: to update in the normal build, and then to plain restore with it. restore is the way back that update names. Both worked on a reader on 2026-12-29: docs/proofs/two-firmwares-on-a-reader.md. install, add and remove are left out of the normal program: a release build has none of their texts, and is 120 KB smaller. restore --other-reader shares its code with restore, and is refused twice. Who types one of the four is told that it is not in this build yet.
<!-- SECTION:NOTES:END -->
