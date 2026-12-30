---
id: ISW-90
title: Save the backup from the page
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:36Z'
<<<<<<< HEAD
updated_date: '2026-12-30T02:39:35Z'
||||||| ae7545a
updated_date: '2026-12-29T22:11:05Z'
=======
updated_date: '2026-12-30T02:34:34Z'
>>>>>>> origin/isw-89
field_updated_at:
<<<<<<< HEAD
  content: '2026-12-29T22:11:05.467Z'
  status: '2026-12-30T02:39:35.853Z'
  assignee: '2026-12-30T02:39:35.853Z'
||||||| ae7545a
  content: '2026-12-29T22:11:05.467Z'
=======
  content: '2026-12-30T02:34:34.359Z'
>>>>>>> origin/isw-89
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-89
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 76000
workflow_history:
  - at: '2026-12-29T22:09:39Z'
    status: To Do
  - at: '2026-12-30T02:39:35Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and the object Backup in installer/web. The flash and its description stay together: see Backup in specs/002-web-installer/data-model.md and "Backup" in plan.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The page compares the bytes with the chip's checksum in memory, and makes no file before they are equal (FR-007, principle III)
- [ ] #2 With showDirectoryPicker both files go into the picked folder, are read again and compared. An older file is never written over
- [ ] #3 Without it both are downloads that the owner gives back once
- [ ] #4 A close that did not come back, a full disk, and a folder that the browser refuses were tried in a browser, and each says what to do
- [ ] #5 A lost description is made again only if the flash file equals the connected reader (FR-030)
- [ ] #6 The page says that the files are private and that a restore needs both (FR-023), and has no way to send them (FR-022)
- [ ] #7 `inkswitch check --backup` takes the page's backup, and the page takes that of the command line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What the page read of the firmwares before (ISW-89) is no part of a backup: the reader may have run since. A backup is one read of the whole flash, held against the chip's own sum, or else each kept piece is compared with that sum first, and all of them are dropped when the connection ends.
<!-- SECTION:NOTES:END -->
