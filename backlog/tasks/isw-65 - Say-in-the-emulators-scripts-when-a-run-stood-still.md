---
id: ISW-65
title: Say in the emulator's scripts when a run stood still
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T00:20:14Z'
updated_date: '2026-12-29T00:48:36Z'
field_updated_at:
  status: '2026-12-29T00:41:44.139Z'
  assignee: '2026-12-29T00:20:44.371Z'
  content: '2026-12-29T00:48:36.501Z'
labels: []
dependencies: []
ordinal: 58000
workflow_history:
  - at: '2026-12-29T00:20:18Z'
    status: To Do
  - at: '2026-12-29T00:20:44Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T00:41:44Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Once in some thousand runs the emulator stands still in the middle of a write, and a script reports a failure that is none of the code. Seen on 2026-12-29 in back.py, in 1 of 404 cuts, and in 1 of 2,399 repeats of that case, there with the menu app of main. In that second run the emulator's clock stood at 0.37 seconds for 20 seconds, and the run went on to its right end after the clock was asked for. That it was the asking which woke it was seen once and is not shown.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A run that ends by its time limit says whether the clock stood, and whether the run went on after it was asked for
- [x] #2 Such a run still counts as failed
- [x] #3 A test app that hangs by itself is not told as one whose clock stood
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Emulator.no_end() in tests/emulator/emulator.py: called by a loop whose time is over. It reads the log, asks for the clock twice, a second apart, and notes both and how many lines came after the first asking.
2. run.py, keys.py, back.py, install.py and remove.py call it. The note is in the kept log.
3. Try it with an app that waits for ever, and with an emulator that is stopped.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tried with an emulator that was stopped by hand: the clock stays the same in both looks, and no line comes. With one that runs, and a limit made too short: the clock goes on. Both runs count as failed.
run.py 22 of 22, keys.py 40 of 40, install.py 106 of 106, add.py 78 of 78, remove.py 132 of 132, back.py 862 starts with 404 cuts, none unexpected. That was before main with ISW-53 was merged into this branch. After it keys.py again, 44 of 44.
Another cause of rare failures was found on the way: on the fast clock of the emulator the 30 seconds of the menu are about one second on the computer. A script that comes that late presses a key too late. keys.py runs on that clock, put_back.py of ISW-17 no longer does.

Two ways to stop an emulator by hand were tried. One that is stopped by its monitor still answers: its clock stays. One that is stopped by a signal to the process answers nothing: the note says so after 20 seconds, that case counts as failed, and the script goes on with the others.
keys.py stays on the fast clock. In its cases that press a key while the 30 seconds run, a script that comes a second late fails the case, and the log then shows "start app0" where the key was awaited. No failure of this kind was seen in it.
<!-- SECTION:NOTES:END -->
