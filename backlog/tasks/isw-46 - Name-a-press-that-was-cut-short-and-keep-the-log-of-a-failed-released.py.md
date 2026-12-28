---
id: ISW-46
title: Name a press that was cut short, and keep the log of a failed released.py
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T19:34:23Z'
updated_date: '2026-12-28T19:34:52Z'
field_updated_at:
  status: '2026-12-28T19:34:52.799Z'
  assignee: '2026-12-28T19:34:52.799Z'
  content: '2026-12-28T19:34:52.799Z'
labels: []
dependencies: []
ordinal: 42000
workflow_history:
  - at: '2026-12-28T19:34:26Z'
    status: To Do
  - at: '2026-12-28T19:34:52Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the reviews of ISW-34. hold() and press() in tests/emulator/emulator.py throw away what wait() gives. A press ends early if the reader's clock stands still or begins anew, and a case that fails then looks like a press the menu lost. And released.py, the longest of these scripts, keeps nothing of a failure unless --keep is given.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A press shorter than asked is named, with both times, in the log and in the printed lines of a case that fails
- [ ] #2 released.py keeps the log of a failure without an option, and prints the file. Pictures of a released firmware are kept only with --keep
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. hold() and press() look at what wait() gives. If it is less than asked, they note which key, how long, and that the clock stood still or began anew. It is a note and no failure: a press of Power that puts the reader to sleep ends so by right.
2. end() writes these notes behind the log, so each kept log has them. keys.py and released.py add them to the line of a case that fails.
3. released.py keeps the log of a failure in tests/emulator/build/failed/, as the others do.
4. Check: a press while the emulator is stopped, and one over a reset, are named. One failure of released.py made on purpose keeps its log. Then keys.py and released.py in full.
The yes to this: the review of ISW-34 by the two sessions that the maintainer lets approve.
<!-- SECTION:PLAN:END -->
