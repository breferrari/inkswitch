---
id: ISW-73
title: Give the emulator's scripts limits by the emulated clock
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T12:40:57Z'
updated_date: '2026-12-29T14:04:32Z'
field_updated_at:
  labels: '2026-12-29T12:41:10.377Z'
  status: '2026-12-29T14:04:32.807Z'
  assignee: '2026-12-29T14:04:32.807Z'
  content: '2026-12-29T14:04:32.807Z'
labels: []
dependencies: []
ordinal: 63000
workflow_history:
  - at: '2026-12-29T12:40:59Z'
    status: To Do
  - at: '2026-12-29T14:04:32Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A limit by the computer's clock measures the computer. On 2026-12-29 put_back.py ran into it twice while other programs ran, and the right lines came right after. The same happened on PR 52. The second run passed each time. The presses go by the emulated clock already.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No case of put_back.py, back.py or chip.py fails because the computer is busy: its limit goes by the reader's clock, and one by the computer's is there only against a program that hangs
- [ ] #2 A case that is wrong still fails, shown by one that is made wrong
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
