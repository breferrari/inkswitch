---
id: ISW-11
title: Read a reader's whole flash in a browser
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:04Z'
updated_date: '2026-12-29T18:11:47Z'
field_updated_at:
  content: '2026-12-27T22:55:03.013Z'
  status: '2026-12-29T18:11:47.883Z'
  assignee: '2026-12-29T18:11:47.883Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies:
  - ISW-6
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 11000
workflow_history:
  - at: '2026-12-27T22:54:05Z'
    status: To Do
  - at: '2026-12-29T18:11:47Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P7, for the web installer that follows as the next feature. On the reader: read 0 to 16 MB with esptool-js in Chrome and in Firefox, compare with the file of P1. Result in docs/proofs/p7-browser-read.md: time, failures, what was needed to make it work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The note says for each browser whether a full read equals the file of P1, and how long it took
- [ ] #2 It names what a web installer has to do differently from the library's own read, if anything
<!-- AC:END -->
