---
id: ISW-73
title: Give the emulator's scripts limits by the emulated clock
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T12:40:57Z'
updated_date: '2026-12-29T14:46:15Z'
field_updated_at:
  status: '2026-12-29T14:42:23.271Z'
  assignee: '2026-12-29T14:04:32.807Z'
  labels: '2026-12-29T12:41:10.377Z'
  content: '2026-12-29T14:46:15.043Z'
labels: []
dependencies: []
ordinal: 63000
workflow_history:
  - at: '2026-12-29T12:40:59Z'
    status: To Do
  - at: '2026-12-29T14:04:32Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T14:42:23Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A limit by the computer's clock measures the computer. On 2026-12-29 put_back.py ran into it twice while other programs ran, and the right lines came right after. The same happened on PR 52. The second run passed each time. The presses go by the emulated clock already.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No case of put_back.py, back.py or chip.py fails because the computer is busy: its limit goes by the reader's clock, and one by the computer's is there only against a program that hangs
- [x] #2 A case that is wrong still fails, shown by one that is made wrong
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. emulator.py gets one stopwatch for all scripts, begun with a start or a case. It is over when the reader's clock passed the limit. A clock that stands still, as in a deep sleep, does not count, and then an end on the computer's clock, some minutes, is there against a program that hangs.
2. The loops of back, install (chip and add use it), keys, put_back, remove, run and update go by it, in place of time.monotonic(). --limit then means seconds on the reader's clock. released.py has such a rule already and takes the shared one.
3. A failure says which of the two ended it, and what both clocks said.
4. A test that needs no emulator, with a made clock: a reader that is slow because the computer is busy goes on, one whose time is over ends, one that stands still ends by the computer's clock.
5. Criterion 2 with the emulator: one case that waits for a line that never comes has to fail. Criterion 1: put_back.py and keys.py run while the computer is loaded on purpose, with a load that leaves it usable.
6. How long a whole run takes stays as it is when nothing fails. No loader, menu or installer code changes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
On 2026-12-29, at 6b7fa52495. The limit is 420 s on the reader's clock for each wait: the menu waits 5 minutes by itself after a key, and 180 s were too few. The computer's clock ends a wait when the reader's stood still for 60 s, or after 20 minutes, so a case that hangs costs about a minute. A clock that a restart sets back is added up. What the computer does, esptool's write in chip.py, has the computer's clock and 5 minutes. esptool's own time limits are not ours, and were not tried under load. The last line of a script counts the waits in vain, those by the reader's clock apart from those where it stood still. update.py has four that it expects: nothing starts after a cut inside the loader. The load: two busy programs for each processor, begun and ended by a script outside the repository, about 3 minutes for each run.

What the load does not show: keys.py from before this change passed 68 of 68 under the same load too. So that run says only that the new one stands it. The two failures of 2026-12-29 that this task began with say more: after 180 s on the computer's clock the reader's was at 4.6 and 6.2 s, and it went on as soon as it was asked. So the emulator stood still, and was not only slow. The new wait asks for the clock at each look, about 20 times a second. That this keeps the emulator going is a conclusion, and was not shown: it happens once in some thousand runs.

After the review: run.py looks for a start too many for 5 s on the reader's clock, and no more for 2 s on the computer's, where a busy computer could have let a wrong case pass. Made wrong on purpose, with the emulator: in keys.py, 'choose the second' with a last step that never comes, and in run.py, 'a power-on opens the menu, a wake does not, slot 0' without its last expected start. Both failed. The load was two processes of 'while True: pass' for each processor, 20 here, begun and killed by the script that ran keys.py or put_back.py. shortest_press may take 20 minutes on a very busy computer, on purpose.
<!-- SECTION:NOTES:END -->
