---
id: ISW-54
title: Measure how long a wake takes with inkswitch
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:29:59Z'
updated_date: '2026-12-29T00:32:03Z'
field_updated_at:
  content: '2026-12-28T23:35:18.422Z'
  status: '2026-12-29T00:32:03.520Z'
  assignee: '2026-12-29T00:32:03.520Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 47000
workflow_history:
  - at: '2026-12-28T23:30:04Z'
    status: To Do
  - at: '2026-12-29T00:32:03Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Our loader checks the whole image at each start, a wake included. Nobody has timed it. Time a wake with an open book, in both firmwares, with inkswitch and without. If it costs time that a reader notices, look at CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP: what it skips, and what then happens to a damaged image. ISW-9 is about the reset reasons and the gesture. This one is about time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The times are written down, with the model, the firmware and how they were taken
- [ ] #2 The maintainer decided whether a wake skips the check
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The time without inkswitch comes from a try of remove (ISW-21), or from a restore made for it with the owner's yes.
<!-- SECTION:NOTES:END -->
