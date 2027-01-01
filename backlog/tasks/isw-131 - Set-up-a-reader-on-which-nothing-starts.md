---
id: ISW-131
title: Set up a reader on which nothing starts
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T15:44:30Z'
updated_date: '2026-12-31T18:23:33Z'
field_updated_at:
  status: '2026-12-31T18:23:33.574Z'
  assignee: '2026-12-31T15:45:25.102Z'
  content: '2026-12-31T18:23:33.574Z'
labels:
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
ordinal: 115000
workflow_history:
  - at: '2026-12-31T15:44:32Z'
    status: To Do
  - at: '2026-12-31T15:45:25Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T16:13:16Z'
    checked: {ac: [1, 2, 3, 4, 5]}
  - at: '2026-12-31T18:23:33Z'
    from: In Progress
    status: Done
    checked: {ac: [6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In installer/core/src/setup.rs. A reader without a whole firmware is refused with InstallRefusal::NoFirmware, also when the owner gives a new one. The agreed screen says for it: Nothing on it can start. Give it a firmware. So the rules have to give a list for it. Nothing starts before the work, so a cut can make nothing worse, but the list still ends each cut as early as it can with something that starts. The backup stays the way back. ISW-127 needs this.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With one new firmware for either slot, or with two, a reader that has none whole gets a list, with and without inkswitch on it
- [x] #2 After the last write a whole firmware starts, and for each cut the plan says whether something starts then
- [x] #3 Without a new firmware it is still refused
- [x] #4 The lists for all readers that have a whole firmware are the same as before
- [x] #5 The page and inkswitch setup give the same list
- [x] #6 Each firmware starts in the emulator after such a set-up
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Seen on 2026-12-31 at ac9464e: setup.py 679 of 679 starts, 86 of them where nothing started before; install.py 106, add.py 79, update.py 32 and remove.py 132, each as expected; chip.py 184 of 184. The page sets such a reader up with a made chip, in setup.test.mjs. The maintainer said yes to the exception in FR-011.
<!-- SECTION:NOTES:END -->
