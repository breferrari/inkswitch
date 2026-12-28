---
id: ISW-34
title: Find the case with keys that failed once
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T10:36:39Z'
updated_date: '2026-12-28T19:26:17Z'
field_updated_at:
  status: '2026-12-28T19:26:17.923Z'
  assignee: '2026-12-28T17:52:01.319Z'
  content: '2026-12-28T19:26:17.923Z'
labels: []
dependencies: []
ordinal: 32000
workflow_history:
  - at: '2026-12-28T10:36:41Z'
    status: To Do
  - at: '2026-12-28T17:52:01Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T19:26:17Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On 2026-12-28 one run of tests/emulator/keys.py passed 23 of 24 cases. Which one failed was not kept, because only the end of the output was looked at. It ran beside run.py and the installer's tests, which were being compiled. Nine full runs after it were clean, four of them at the same time. Until this is found: keep the whole output of keys.py, and not its end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A case that fails leaves its name and its whole log in a file, without an option
- [x] #2 The cause is found and fixed, or 50 runs beside a compiler are clean and the task says so
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
What was found, before any change: with three busy loops for each core, two of three full runs failed (one with two cases, one with one). With one loop for each core, three of three were clean, and so were three on an idle computer. Three cases were then run 90 times under 30 loops, with the time of each key and line: four failed, all in one way. The menu said that it had moved, the next key went down 0.2 seconds later for 0.1 seconds, and the menu never saw it. After five minutes on the reader's clock it started the one used last, or slept. press() in emulator.py counts on the computer's clock, and a busy computer may not let the emulator run at all in that time, or not far enough for the menu to have seen the last key go up, which takes 60 ms.
1. press() waits and holds on the reader's own clock, which WithClock reads already: 200 ms up, then down for 100 ms. Emulator gets that door for all scripts, and WithClock keeps only what is different, the speed. In a deep sleep that clock may stand still, so each wait also ends after some seconds of the computer's.
2. A case that fails leaves its name and its whole log in tests/emulator/build/failed/, without an option, and the line of the failure names the file. The same for run.py, install.py, add.py and remove.py, whose --logs gets that folder as its default. build/ is not in git.
3. Check: the three cases 300 times under 30 loops, ten full runs of keys.py under them, and one full run of each script that uses emulator.py.
Not known: whether the case that failed on 2026-12-28 was one of these. It ran beside compilers, which fits.
Not changed: the menu. What a quick second press does on a reader is looked at in ISW-9.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The cause: press() counted on the computer's clock. On a busy computer the emulator may not run at all in that time, so the menu never saw the key go down. Now each press, and each wait in released.py, counts on the reader's clock.
Checked under 30 busy loops on 10 cores: the three cases that had failed, 300 times, and ten full runs of keys.py, with no failure. Before the change 4 of 90 and two of three full runs failed. released.py was clean three times under that load.
Checked without load: released.py, run.py 22 of 22, install.py 106 of 106, add.py 78 of 78, remove.py 132 of 132, chip.py 39 of 39 twice, record.py once.
The first criterion: run.py, keys.py, install.py, add.py and remove.py were made to fail with a time limit of 0.1 seconds, and each kept its logs. That of chip.py was not made to fail.
The new case for the shortest press fails on a menu that takes a key at one look, and on one that looks every 60 ms.
Which case failed on the morning of 2026-12-28 was never found out. That it was a lost press is likely, not proven.
<!-- SECTION:NOTES:END -->
