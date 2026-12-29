---
id: ISW-98
title: Go on after a cut from the page
status: To Do
assignee: []
created_date: '2026-12-29T22:10:01Z'
updated_date: '2026-12-29T22:11:08Z'
field_updated_at:
  content: '2026-12-29T22:11:08.064Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-97
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 84000
workflow_history:
  - at: '2026-12-29T22:10:04Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The object Work in installer/web and web/page/. What was begun is read from the reader and the backup, never from the page's memory.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a cut at each write, a page opened anew finishes the work or puts the backup back (FR-012, SC-002)
- [ ] #2 The page says what the reader does until then
- [ ] #3 The names come from the record on the reader if it is there
- [ ] #4 A failed write stops the work and says what to do next (FR-010)
<!-- AC:END -->
