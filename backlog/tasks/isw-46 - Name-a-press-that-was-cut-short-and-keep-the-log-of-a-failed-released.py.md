---
id: ISW-46
title: Name a press that was cut short, and keep the log of a failed released.py
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T19:34:23Z'
updated_date: '2026-12-28T19:59:45Z'
field_updated_at:
  status: '2026-12-28T19:59:45.507Z'
  assignee: '2026-12-28T19:34:52.799Z'
  content: '2026-12-28T19:59:45.507Z'
labels: []
dependencies: []
ordinal: 42000
workflow_history:
  - at: '2026-12-28T19:34:26Z'
    status: To Do
  - at: '2026-12-28T19:34:52Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T19:59:45Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the reviews of ISW-34. hold() and press() in tests/emulator/emulator.py throw away what wait() gives. A press ends early if the reader's clock stands still or begins anew, and a case that fails then looks like a press the menu lost. And released.py, the longest of these scripts, keeps nothing of a failure unless --keep is given.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A press shorter than asked is named, with both times, in the log and in the printed lines of a case that fails
- [x] #2 released.py keeps the log of a failure without an option, and prints the file. Pictures of a released firmware are kept only with --keep
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. hold() and press() look at what wait() gives. If it is less than asked, they note which key, how long, and that the clock stood still or began anew. It is a note and no failure: a press of Power that puts the reader to sleep ends so by right.
2. end() writes these notes behind the log, so each kept log has them. keys.py and released.py add them to the line of a case that fails.
3. released.py keeps the log of a failure in tests/emulator/build/failed/, as the others do.
4. Check: a press while the emulator is stopped, and one over a reset, are named. One failure of released.py made on purpose keeps its log. Then keys.py and released.py in full.
The yes to this: the review of ISW-34 by the two sessions that the maintainer lets approve.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Seen: with the emulator stopped during a press, keys.py says 'never said: menu: at 1; down was down 0.000 s of 0.1, then the clock stood still', and the log has the same line. released.py does so too, and names its log. An emulator that was killed in the middle is named as gone.
The plan was wrong in one thing: the reader's clock does not begin anew. It ran on over restarts, a sleep, a wake and a reset, in both kinds of emulator. So that case is gone from wait(), and record.py no longer counts for it.
keys.py 40 of 40, released.py 3 of 3, run.py 22 of 22, record.py once. The scripts that press nothing besides run.py were not run again.
<!-- SECTION:NOTES:END -->
