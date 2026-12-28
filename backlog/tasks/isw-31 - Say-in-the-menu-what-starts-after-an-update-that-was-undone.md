---
id: ISW-31
title: Say in the menu what starts after an update that was undone
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T10:17:27Z'
updated_date: '2026-12-28T11:40:40Z'
field_updated_at:
  status: '2026-12-28T11:40:40.010Z'
  assignee: '2026-12-28T11:35:51.639Z'
  content: '2026-12-28T11:40:40.010Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 29000
workflow_history:
  - at: '2026-12-28T10:17:29Z'
    status: To Do
  - at: '2026-12-28T11:35:51Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T11:40:40Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the review of ISW-15. The menu says that an update did not say it works, but not which firmware starts now. And if the undone update was the only entry in otadata, the menu says that there is nothing to start, while both slots may hold good images.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After an update that is not confirmed, the menu names the firmware that starts without a key
- [x] #2 With no valid entry in otadata and a good image in a slot, the menu does not say that there is nothing to start
- [x] #3 The emulator has a case for both
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
What the menu says is decided in menu_main.c today, in one chain of ifs that no test on a computer reaches. With no slot named by otadata it prints 'nothing to start', also when both slots hold good images, and the screen says nothing at all.

1. common/: isw_menu_reason() decides why the menu says something: nothing usable, nothing named, crashes, no start, an update not confirmed, a firmware overwritten. It gets what the slots, otadata, the loader's count and the reset reason say. Its order stays as it is, with one change: an update that is not confirmed comes before 'nothing named'. Tests on a computer first.
2. menu/main/: the words for each reason, in a file of their own beside the drawing. A message may have a second line.
   - not confirmed, and another firmware starts: 'An update did not say it works.' and '<name> starts instead.'
   - not confirmed, and none is named: the same first line, and 'Choose what to start.'
   - none named, and a good image is there: 'Choose what to start.'
   - no good image: 'There is no firmware to start.'
3. keys.py: a case for an undone update that was the only entry, one for an empty otadata with two good images, and a picture of the menu after an undone update.
The pictures that are there and the recording in the README do not change.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Criterion 1: 'Reset in an update that is not confirmed' in keys.py, with undone.png. The name is only given if that slot has an image and is not the update's own.
Criterion 2: 'otadata is empty, and there is a record' and 'choose without a record'.
Criterion 3: the same, and 'the update that is not confirmed is the only entry'.
common/test/test_why.c has the order of the reasons. An update that was undone without the menu is a task of its own.
<!-- SECTION:NOTES:END -->
