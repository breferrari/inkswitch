---
id: ISW-88
title: Pick the reader, connect, and stop at a wrong one
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:30Z'
updated_date: '2026-12-29T23:48:47Z'
field_updated_at:
  content: '2026-12-29T22:50:41.975Z'
  status: '2026-12-29T23:48:47.395Z'
  assignee: '2026-12-29T23:48:47.395Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-84
  - ISW-85
  - ISW-82
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 74000
workflow_history:
  - at: '2026-12-29T22:09:33Z'
    status: To Do
  - at: '2026-12-29T23:48:47Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ for the picker and the model question, web/reader/ from tests/browser, and the object Check in installer/web. The port's window needs a click of its own. Builds on ISW-82.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A model without support can be seen and not picked, and leads to no connection (FR-005)
- [ ] #2 Any other answer than X4 Pro to the model question stays on that step, says why, and offers no way on (FR-004)
- [ ] #3 The recorded table of the BOOX Picco, picked as an X4 Pro, stops at connect, is told to be another reader, and nothing is written
- [ ] #4 The locks of the chip are read first, and a closed one, or one that cannot be read, stops before any write (FR-028)
- [ ] #5 A newer inkswitch, table or record than the page knows stops all but the read (FR-029)
- [ ] #6 All commands go through one guard, and its test tries each one that is not on the list (FR-006)
- [ ] #7 It passes in Chromium and in Firefox against the emulated chip
- [ ] #8 A slot that holds a release for another model, by its checksum in the project's list, stops the page at connect
- [ ] #9 Where a slot or a file is compared with what was seen, a file with a seen version and another SHA-256 is not called seen (ISW-84)
<!-- AC:END -->
