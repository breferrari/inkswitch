---
id: ISW-89
title: Show what is on the reader
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:33Z'
updated_date: '2026-12-30T02:34:59Z'
field_updated_at:
  status: '2026-12-30T02:34:59.351Z'
  assignee: '2026-12-30T01:54:15.088Z'
  content: '2026-12-30T02:34:59.351Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-88
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 75000
workflow_history:
  - at: '2026-12-29T22:09:36Z'
    status: To Do
  - at: '2026-12-30T01:54:15Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T02:34:32Z'
    checked: {ac: [1, 2, 3, 4]}
  - at: '2026-12-30T02:34:59Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ for both slots and the small parts below them, from the report of Check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both slots show name and version, for one firmware, for two, and with inkswitch
- [x] #2 The small parts are shown in an owner's words, and offsets only when asked for
- [x] #3 A firmware on trial, an undone update and a damaged slot are each told apart (FR-001)
- [x] #4 A screen reader gets the same as the eye (FR-026)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
- `installer/core/src/overview.rs` goes on where `check` ends. It asks for otadata, the record and each firmware to its length, and never for settings, files or a crash log.
- Name and version come from the record if its hash fits, else from the firmware, by the search that the boot menu has too. Both searches run on `common/testdata/versions.txt`. What cannot be shown is passed on as nothing.
- `Check` gives it to the page after a second call, so the contract stays as it is.
- `web/page/overview.js` draws the two slots, and a table with sizes and offsets that opens on a click. A read can be stopped.
- Tests: the rules in memory, the page in a browser with a made chip for each state and with what a screen reader gets, and the emulated chip.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
1 and 3: installer/core/tests/overview.rs, and web/test/overview.test.mjs in the page. 2: the table is closed at first, held by a test. 4: the page's test reads the accessibility tree of a Chromium. Firefox does not give it, so the test is skipped there. Nobody listened to it yet: that is ISW-102. No reader was connected. The half minute for a firmware is reckoned from the 16 MB of docs/proofs/p7-browser-read.md.
<!-- SECTION:NOTES:END -->
