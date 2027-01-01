---
id: ISW-122
title: Keep what the page read first for the backup
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:34:14Z'
updated_date: '2027-01-01T15:36:14Z'
field_updated_at:
  status: '2027-01-01T15:36:14.035Z'
  assignee: '2027-01-01T15:36:14.035Z'
labels: []
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 106000
workflow_history:
  - at: '2026-12-31T11:34:16Z'
    status: To Do
  - at: '2027-01-01T15:36:14Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on a reader on 2026-12-31: the first look of the page reads both firmwares whole, and the backup reads them once more. Keep the bytes of the first look in web/page and web/reader, and read only the rest for the backup. The MD5 of the whole flash that the chip gives at the end still says whether the backup is right.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The backup asks the chip only for what the first look did not read
- [ ] #2 If the MD5 at the end is another one, all is read anew, and no file is made from the first bytes
- [ ] #3 The time of a backup before and after is written down
<!-- AC:END -->
