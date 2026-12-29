---
id: ISW-97
title: Install from the page after one typed yes
status: To Do
assignee: []
created_date: '2026-12-29T22:09:58Z'
updated_date: '2026-12-29T22:11:07Z'
field_updated_at:
  content: '2026-12-29T22:11:07.735Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-91
  - ISW-93
  - ISW-96
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 83000
workflow_history:
  - at: '2026-12-29T22:10:01Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and the objects Plan and Work in installer/web for set-up. Behind `untried`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list shows the flash as it will be, what changes, goes and stays, and names the files of the backup (FR-008)
- [ ] #2 It says what was seen in an emulator only, never seen, or is newer than what was seen (FR-020)
- [ ] #3 Nothing is written before the typed yes, and that yes covers the whole list
- [ ] #4 Each write is compared with the chip's checksum (FR-010)
- [ ] #5 The page and `inkswitch setup` leave the same flash (SC-003)
- [ ] #6 It passes in Chromium and in Firefox, for each starting point of the draft
<!-- AC:END -->
