---
id: ISW-44
title: Let add take the slot without a whole firmware
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T15:32:39Z'
updated_date: '2026-12-28T15:47:11Z'
field_updated_at:
  status: '2026-12-28T15:46:43.176Z'
  assignee: '2026-12-28T15:46:43.176Z'
  content: '2026-12-28T15:47:11.609Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 40000
workflow_history:
  - at: '2026-12-28T15:32:41Z'
    status: To Do
  - at: '2026-12-28T15:46:43Z'
    from: To Do
    status: In Progress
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
One case changes: otadata names a slot that holds no whole firmware, and the other slot holds one. Today add takes the slot with the only whole firmware and refuses. All other cases keep their lists of writes, and that is compared with main byte for byte.

1. plan(): the firmware that stays is the one that otadata names, if it is whole. Else it is the first whole one. The slot to write is the other one. --slot goes before all of this, as now. If no slot holds a whole firmware, it refuses as now. An update on trial is still refused before that.
2. The first write lets otadata name the firmware that stays, and the image comes after it, as with --slot today. So from the first write on the whole firmware starts, also after each cut. The test that cuts every write gets this case, with a named slot that is damaged, cut off or empty.
3. The question says of what goes that it is no whole firmware, if so. Today it only gives it no name.
4. The contract and the usage text say which slot it takes.

With it, from mind's review of PR 34: install and remove say too that the owner may reset the reader, but not after a cut in the loader or the table, where it does not help.
<!-- SECTION:PLAN:END -->
