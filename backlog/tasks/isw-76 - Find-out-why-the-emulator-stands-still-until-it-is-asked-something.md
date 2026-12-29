---
id: ISW-76
title: Find out why the emulator stands still until it is asked something
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T14:43:33Z'
updated_date: '2026-12-29T16:51:26Z'
field_updated_at:
  status: '2026-12-29T16:51:26.079Z'
  assignee: '2026-12-29T16:51:26.079Z'
labels: []
dependencies: []
ordinal: 64000
workflow_history:
  - at: '2026-12-29T14:43:35Z'
    status: To Do
  - at: '2026-12-29T16:51:26Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Twice on 2026-12-29 the reader's clock stood at 4.6 and 6.2 s after 180 s of the computer's, and went on when a script asked for it. The waits ask at each look since ISW-73, which goes around it. A wait that asks nothing, such as esptool's in chip.py, may still meet it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A firmware that prints a line each second runs for minutes with nothing asked of the emulator, many times and also on a busy computer, and the lines are counted
- [ ] #2 The cause is named with its source, or the note says what was ruled out
- [ ] #3 If chip.py can meet it, its waits are changed
<!-- AC:END -->
