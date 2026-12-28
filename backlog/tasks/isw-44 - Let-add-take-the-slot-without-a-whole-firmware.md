---
id: ISW-44
title: Let add take the slot without a whole firmware
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T15:32:39Z'
updated_date: '2026-12-28T15:57:26Z'
field_updated_at:
  status: '2026-12-28T15:57:26.102Z'
  assignee: '2026-12-28T15:46:43.176Z'
  content: '2026-12-28T15:57:26.102Z'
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
  - at: '2026-12-28T15:57:26Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-42. If otadata names a slot that holds no whole firmware, add takes the other slot by default, which has the only whole one, and then refuses. Nothing is harmed, and --slot is the way out. The slot that an owner expects is the one without a whole firmware, if there is exactly one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Without --slot, and with one slot that holds no whole firmware, add writes into that one
- [x] #2 The firmware that stays is the one that starts from the first write on, also after each cut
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the reviews of the plan, all taken:
- An update on trial whose slot holds no whole firmware has words of its own. 'Start it once' does not help there: nothing starts, and a start by hand leaves the entry as it is. Choosing the other firmware in the menu ends the trial, in both states. tests/emulator/keys.py holds that.
- If no slot holds a whole firmware, the refusal says that, also with an update on trial.
- core/tests/add_lists.txt has every list of writes that an addition can have on 80 made flashes, with each --slot: 240 lines. A test compares them. It was filled from the code before this change: six lines changed from a refusal to a list, the others that changed are refusals with another reason.
- install and remove say that the owner may reset the reader, and what that can cost.
- What the installer calls whole and the loader does not is ISW-45.
<!-- SECTION:NOTES:END -->
