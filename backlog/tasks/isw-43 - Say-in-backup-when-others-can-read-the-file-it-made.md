---
id: ISW-43
title: Say in backup when others can read the file it made
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T14:50:55Z'
updated_date: '2026-12-28T17:44:36Z'
field_updated_at:
  status: '2026-12-28T17:44:36.054Z'
  assignee: '2026-12-28T17:39:24.766Z'
  content: '2026-12-28T17:44:36.054Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 39000
workflow_history:
  - at: '2026-12-28T14:50:58Z'
    status: To Do
  - at: '2026-12-28T17:39:24Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T17:44:36Z'
    from: In Progress
    status: Done
    checked: {ac: [1]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-41. Some disks take the rights of a file and do not have them. On such a disk backup says nothing today, and install refuses the same place later. On a Mac a FAT disk is not such a case: there it belongs to whoever mounted it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 backup looks at the rights of the file after it was made, and says so if others can read it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A failing test in installer/cli/tests/backup.rs: the stand-in for esptool gives the file rights for everybody while it writes it, as a disk without such rights does. The backup succeeds and says so.
2. files.rs: others_can_read(path), true if the group or anybody else has the right to read. On a system without such rights it is false, because backup says its own sentence there before it starts.
3. backup.rs, settle(): after both files have their names, look at both. If others can read one, say it as the last thing, after 'Keep both, and share neither': 'Others on this computer may be able to read them: this disk does not keep the rights that they were made with.' and 'Move both to another disk, and take the rights of others away there: chmod 600 <file> <file>.toml'. The chmod is needed, because a move takes the wide rights along.
4. It stays a success: the backup is whole, and the owner may have no other disk. install and add refuse such a disk already, before they read anything.
5. The contract says it in the line of backup.
Not looked at: access lists, and the rights of the folder. On a Mac a FAT disk belongs to whoever mounted it, so nothing is said there. Not tried on a real FAT disk under Linux, only with the stand-in.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- backup looks twice: at its empty file before the read, when the owner can still stop, and at both files under their last names as the last thing. Both reviewers asked for the first one.
- installer/cli/tests/backup.rs holds the second look with five kinds of rights. The first look was not seen to speak: it needs a disk that does not keep rights, and this Mac mounts none without more rights than the work has. No test fails without it.
- Neither was tried on a real FAT disk under Linux.
<!-- SECTION:NOTES:END -->
