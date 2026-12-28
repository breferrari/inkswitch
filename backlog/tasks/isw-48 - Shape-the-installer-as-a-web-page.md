---
id: ISW-48
title: Shape the installer as a web page
status: To Do
assignee: []
created_date: '2026-12-28T21:51:12Z'
labels: []
dependencies:
  - ISW-20
  - ISW-21
  - ISW-35
ordinal: 44000
workflow_history:
  - at: '2026-12-28T21:51:16Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer wants the installer to end as a web page: connect the reader over USB, make the backup, install, add, remove. It is the last step, after the command line was tried on a reader. The rules in installer/core build for a browser already. What is missing is the page, and what talks to the reader from there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Prior work to look at first: github.com/crosspoint-reader/crosspoint-tools, MIT, read at commit a329bca on 2026-12-28. Read in the source only, not tried on a reader:
- src/lib/flasher.js talks to a reader from a browser over USB. It reads the partition table, reads and writes the whole flash, and compares by MD5.
- Its normal flash goes by the table on the reader, so on one with inkswitch it should write into a slot of ours, and not over the menu.
- Its repair for the X4 Pro writes a loader, the table as sold and an empty otadata, and CrossPoint into the first slot if asked. nvs stays. So it should also take inkswitch off a reader, and the second firmware is lost by that. That is a second way back to name in the guide (ISW-22), once it was tried.
- Its repair makes no backup first. Ours has to, by principle III.
To decide: a page of our own, or a part of that site, which its owners would have to want.
<!-- SECTION:NOTES:END -->
