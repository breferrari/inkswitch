---
id: ISW-61
title: Show a version for a firmware whose image names none
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:38Z'
updated_date: '2026-12-29T01:01:49Z'
field_updated_at:
  status: '2026-12-29T01:01:49.463Z'
  assignee: '2026-12-29T00:59:24.845Z'
  content: '2026-12-29T01:01:49.463Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 54000
workflow_history:
  - at: '2026-12-28T23:30:42Z'
    status: To Do
  - at: '2026-12-29T00:59:24Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T01:01:49Z'
    from: In Progress
    status: Done
    checked: {ac: [1]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The menu shows a version for CrossPoint and none for CrossInk 2.1.0, seen on a reader on 2026-12-29. Many images carry the name of a library instead of their own. Find where the version of such a firmware can come from: the owner, the file's name, or the profile.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After add with CrossInk 2.1.0, the menu shows its version, or the task says why it cannot
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Begin with profiles/firmwares.txt, which says where known firmwares keep their version. An entry there may be enough.

CrossInk 2.1.0 has its version behind the name it gives to web servers. That text is in the released file once, and not in CrossPoint 2.1.0. An entry in profiles/firmwares.txt is enough.
In the emulator, with CrossPoint 2.1.0 and CrossInk 2.1.0 as released in the two slots, and a record that has no versions, as after add: the menu shows 2.1.0 and 2.1.0-x4-pro. The version is shown as the firmware writes it, with the name of the reader behind it.
The installer reads the same entry, so it can suggest the name CrossInk for that file.
On a reader, the version comes at the first opening of a menu app that has this entry. The firmware need not be added again.
A firmware without an entry, and with the name of a library in its image, still has no version. That is a normal case.
<!-- SECTION:NOTES:END -->
