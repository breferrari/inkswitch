---
id: ISW-44
title: Let add take the slot without a whole firmware
status: To Do
assignee: []
created_date: '2026-12-28T15:32:39Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 40000
workflow_history:
  - at: '2026-12-28T15:32:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-42. If otadata names a slot that holds no whole firmware, add takes the other slot by default, which has the only whole one, and then refuses. Nothing is harmed, and --slot is the way out. The slot that an owner expects is the one without a whole firmware, if there is exactly one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Without --slot, and with one slot that holds no whole firmware, add writes into that one
- [ ] #2 The firmware that stays is the one that starts from the first write on, also after each cut
<!-- AC:END -->
