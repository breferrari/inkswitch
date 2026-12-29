---
id: ISW-81
title: Try the backup of another reader on a real one
status: To Do
assignee: []
created_date: '2026-12-29T18:25:59Z'
labels:
  - waits
dependencies:
  - ISW-39
ordinal: 69000
workflow_history:
  - at: '2026-12-29T18:26:02Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a second reader. restore --other-reader was tried on an emulated reader alone. The option stays in the feature untried until this was seen. It touches a reader, so each run needs its owner's yes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The backup of one reader is on another of the same model, that one starts, and the proof says what it copied
- [ ] #2 The backup that the command made of the second reader brings that one back
<!-- AC:END -->
