---
id: ISW-65
title: Say in the emulator's scripts when a run stood still
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T00:20:14Z'
updated_date: '2026-12-29T00:20:44Z'
field_updated_at:
  status: '2026-12-29T00:20:44.371Z'
  assignee: '2026-12-29T00:20:44.371Z'
  content: '2026-12-29T00:20:44.371Z'
labels: []
dependencies: []
ordinal: 58000
workflow_history:
  - at: '2026-12-29T00:20:18Z'
    status: To Do
  - at: '2026-12-29T00:20:44Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Once in some thousand runs the emulator stands still in the middle of a write, and a script reports a failure that is none of the code. Seen on 2026-12-29 in back.py, in 1 of 404 cuts, and in 1 of 2,399 repeats of that case, there with the menu app of main. In that second run the emulator's clock stood at 0.37 seconds for 20 seconds, and the run went on to its right end after the clock was asked for. That it was the asking which woke it was seen once and is not shown.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A run that ends by its time limit says whether the clock stood, and whether the run went on after it was asked for
- [ ] #2 Such a run still counts as failed
- [ ] #3 A test app that hangs by itself is not told as one whose clock stood
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Emulator.no_end() in tests/emulator/emulator.py: called by a loop whose time is over. It reads the log, asks for the clock twice, a second apart, and notes both and how many lines came after the first asking.
2. run.py, keys.py, back.py, install.py and remove.py call it. The note is in the kept log.
3. Try it with an app that waits for ever, and with an emulator that is stopped.
<!-- SECTION:PLAN:END -->
