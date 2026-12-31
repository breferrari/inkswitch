---
id: ISW-126
title: Keep the backup in the browser by itself
status: To Do
assignee: []
created_date: '2026-12-31T11:56:22Z'
updated_date: '2026-12-31T13:29:25Z'
field_updated_at:
  content: '2026-12-31T13:29:25.311Z'
labels:
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-122
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
documentation:
  - doc-2
ordinal: 110000
workflow_history:
  - at: '2026-12-31T11:56:26Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/files and web/page. The backup is the first part of the work, after the yes. The page keeps it in the storage of the browser, reads it back and compares it with the reader's own checksum, and gives a copy as one download. No folder is asked for, and no file is asked back. FR-007 has the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After the yes a backup is made, kept and checked without another click, and a write begins only then (principle III)
- [ ] #2 If the browser has no room or refuses, nothing is written and the page says what to do
- [ ] #3 Tried in Chromium and in Firefox
- [ ] #4 The form of the download is settled, and FR-030 says it
- [ ] #5 A proof of its own replaces the folder window of p9-browser-backup.md
- [ ] #6 The page says that the backup holds passwords
- [ ] #7 Put it back as it was takes the kept backup without a file
- [ ] #8 Restore a backup lists the kept ones by date and by what they hold, with a way to delete each, and takes a file too
- [ ] #9 The file name on the last screen gives the file again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The mock shows the list, Delete and the link now.
<!-- SECTION:NOTES:END -->
