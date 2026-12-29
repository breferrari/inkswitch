---
id: ISW-76
title: Find out why the emulator stands still until it is asked something
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T14:43:33Z'
updated_date: '2026-12-29T18:10:41Z'
field_updated_at:
  status: '2026-12-29T18:09:14.240Z'
  assignee: '2026-12-29T16:51:26.079Z'
  content: '2026-12-29T18:10:41.853Z'
labels: []
dependencies: []
ordinal: 64000
workflow_history:
  - at: '2026-12-29T14:43:35Z'
    status: To Do
  - at: '2026-12-29T16:51:26Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T18:09:14Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Twice on 2026-12-29 the reader's clock stood at 4.6 and 6.2 s after 180 s of the computer's, and went on when a script asked for it. The waits ask at each look since ISW-73, which goes around it. A wait that asks nothing, such as esptool's in chip.py, may still meet it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A firmware that prints a line each second runs for minutes with nothing asked of the emulator, many times and also on a busy computer, and the lines are counted
- [x] #2 The cause is named with its source, or the note says what was ruled out
- [x] #3 If chip.py can meet it, its waits are changed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Two small firmwares outside the repository: one prints a line each second, one is silent for 10 s with a look at the keys every 10 ms, as the menu does, and then prints one line and restarts. 2. A script reads the log file alone and asks the emulator nothing. 3. Read QEMU's source at the version used, and its tracker, for the cause. 4. The same count without -icount, as chip.py starts it. Set before the counted runs: an emulator stood still if its log got no line for 20 s on the computer's clock and its process used less than 1 s of processor time in them. One that uses more is slow, not still. Tried at most: 6000 starts of the silent one, 10 at once, and 5 minutes of the printing one, 10 at once, each quiet and beside a load that the script begins and ends. If none stands still by then, the note says so. When one does: a sample of its threads, then one question.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added before its first counted run: the menu app of back.py that writes a firmware from an emulated card, 6000 starts at most, 10 at once, half of them beside the load, with the same rule for what stood still. Why: QEMU's issue 4914 describes a wake-up that is lost when the emulated chip reads a card or a flash while the main loop is being woken, and both scripts that met the fault, back.py and put_back.py, use a card.

It did not happen again: 12,000 starts and 40 emulators for 5 minutes each, half of all beside a load. docs/proofs/emulator-that-stood-still.md has the counts, what they rule out, and a suspect in QEMU's tracker, issue 4914. Criterion 2 is met by what was ruled out: the cause is not known. chip.py is not changed, because nothing showed that it can meet this. That it cannot is not shown.

The description says twice: a third stop, in back.py with the clock at 0.37 s, was found in the notes later. If it stands still again, open a new task and link the page.
<!-- SECTION:NOTES:END -->
