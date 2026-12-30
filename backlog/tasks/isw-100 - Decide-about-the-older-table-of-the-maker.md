---
id: ISW-100
title: Decide about the older table of the maker
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:10:08Z'
updated_date: '2026-12-30T06:31:01Z'
field_updated_at:
  content: '2026-12-29T22:11:08.709Z'
  status: '2026-12-30T06:31:01.686Z'
  assignee: '2026-12-30T06:31:01.686Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies:
  - ISW-93
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 86000
workflow_history:
  - at: '2026-12-29T22:10:10Z'
    status: To Do
  - at: '2026-12-30T06:31:01Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A reader that shipped with the partition called `spiffs` keeps that table, and install refuses it today. The maintainer decides whether it is taken. Before the page goes public: until then SC-001 holds only for readers with the newer table.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A note says what differs between the two tables, from sources
- [ ] #2 The maintainer's decision is recorded
- [ ] #3 If it is taken: install and the page take it, and the emulator shows it with cuts
- [ ] #4 If not: the refusal says why in an owner's words
<!-- AC:END -->
