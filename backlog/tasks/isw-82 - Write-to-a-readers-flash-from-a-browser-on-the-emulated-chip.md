---
id: ISW-82
title: Write to a reader's flash from a browser, on the emulated chip
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T19:35:41Z'
updated_date: '2026-12-29T19:36:00Z'
field_updated_at:
  status: '2026-12-29T19:36:00.433Z'
  assignee: '2026-12-29T19:36:00.433Z'
labels: []
dependencies:
  - ISW-11
references:
  - docs/proofs/p7-browser-read.md
ordinal: 70000
workflow_history:
  - at: '2026-12-29T19:35:44Z'
    status: To Do
  - at: '2026-12-29T19:36:00Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the web installer (ISW-23) has to write, and ISW-11 proved only the read. A test page writes to the emulated chip through esptool-js, and the chip's own checksum is compared. Nothing is written to a real reader, and the page is not the installer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A write of an app image and of a 4 KB sector arrives whole by the chip's own checksum, and nothing beside it changes
- [ ] #2 Only the write commands that are named may pass, and only inside the ranges that were announced. No fuse, no erase of the whole chip
- [ ] #3 After a cut in the middle of a write, the page connects again and brings the flash to the wanted state
- [ ] #4 It passes in Chromium and in Firefox against the emulated chip
- [ ] #5 A proof in docs/proofs says what was seen, and what only a reader can show
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A failing test in tests/browser for each criterion. 2. The guard's list gets a second mode for writes, with ranges given before. The read page keeps its list. 3. writer.js beside reader.js: write one piece, ask the chip for its MD5, stop at the first difference. 4. Runs under Node with the emulated chip, then in both browsers in the Linux VM, with a cut. 5. The proof, AGENTS.md and CI for the tests that need no emulator.
<!-- SECTION:PLAN:END -->
