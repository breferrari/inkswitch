---
id: ISW-99
title: Update inkswitch from the page
status: To Do
assignee: []
created_date: '2026-12-29T22:10:04Z'
updated_date: '2026-12-29T22:11:08Z'
field_updated_at:
  content: '2026-12-29T22:11:08.396Z'
labels:
  - phase-6
  - US4
milestone: 002-web-installer
dependencies:
  - ISW-91
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 85000
workflow_history:
  - at: '2026-12-29T22:10:07Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The objects Plan and Work in installer/web for update, and web/page/. Behind `untried` until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Only the loader and the menu app differ afterwards
- [ ] #2 It asks for a backup and a typed yes first (principle III)
- [ ] #3 A cut at each write is finished by a page opened anew
- [ ] #4 A newer inkswitch than that of the page is left alone (FR-029)
- [ ] #5 It passes in Chromium and in Firefox against the emulated chip
<!-- AC:END -->
