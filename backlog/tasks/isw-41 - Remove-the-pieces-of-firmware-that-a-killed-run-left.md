---
id: ISW-41
title: Remove the pieces of firmware that a killed run left
status: To Do
assignee: []
created_date: '2026-12-28T13:24:33Z'
updated_date: '2026-12-28T13:24:36Z'
field_updated_at:
  content: '2026-12-28T13:24:36.466Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-40
ordinal: 37000
workflow_history:
  - at: '2026-12-28T13:24:35Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
esptool gets pieces of firmware as files in a folder of the program, in the computer's temporary folder. It is removed at the end, but not when the program is killed. A released image holds nothing of its owner. One that the owner built can hold a network's password or a key, such as those of ESPHome. From inkslate's review of ISW-40, which took the backup out of there. mind's view in the same review: code that deletes folders is a risk of its own, so it has to be the narrowest that works.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At its start a run removes the files that a killed run left, by the names that this program gives, and then the empty folder. Never a whole tree
- [ ] #2 A folder of a run that still goes on, a link, and a folder of somebody else stay
- [ ] #3 The README no longer asks the owner to delete them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
From the first plan of ISW-40: each run holds a file lock in its folder, which the system frees when it ends, also when it is killed. A run takes the lock of a left-over folder before it removes anything in it. A folder without a lock file is left alone. The tests have a temporary folder of their own.
<!-- SECTION:PLAN:END -->
