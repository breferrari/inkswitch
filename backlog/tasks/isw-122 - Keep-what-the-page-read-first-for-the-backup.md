---
id: ISW-122
title: Keep what the page read first for the backup
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:34:14Z'
updated_date: '2027-01-01T17:04:01Z'
field_updated_at:
  status: '2027-01-01T17:04:01.326Z'
  assignee: '2027-01-01T15:36:14.035Z'
  content: '2027-01-01T17:04:01.327Z'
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
  - at: '2027-01-01T17:04:01Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on a reader on 2026-12-31: the first look of the page reads both firmwares whole, and the backup reads them once more. Keep the bytes of the first look in web/page and web/reader, and read only the rest for the backup. The MD5 of the whole flash that the chip gives at the end still says whether the backup is right.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The backup asks the chip only for what the first look did not read
- [x] #2 If the MD5 at the end is another one, all is read anew, and no file is made from the first bytes
- [x] #3 The time of a backup before and after is written down
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
web/reader/seen.js keeps what the look read, for as long as the reader is connected. The backup reads the rest. Another checksum of the chip drops it all and reads anew, once (web/test/seen.test.mjs and backup.test.mjs). On the emulated chip, with two firmwares of 2 MB, the click took 231 s to the saved backup before and 175 s after, both measured at the same time on one computer. The look took 61 s in both. A reader was not timed: that is in ISW-92. Two things from the review of ISW-127 came along: the read-only mark is not named where the very file of a slot is given again, and file.rs says when it has no firmware.
<!-- SECTION:NOTES:END -->
