---
id: ISW-126
title: Keep the backup in the browser by itself
status: To Do
assignee: []
created_date: '2026-12-31T11:56:22Z'
labels:
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-122
references:
  - specs/002-web-installer/spec.md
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
- [ ] #3 The page says that the backup holds passwords, and deletes it from the browser on a click
- [ ] #4 Restore takes the kept backup without a file
- [ ] #5 Tried in Chromium and in Firefox
<!-- AC:END -->
