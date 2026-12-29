---
id: ISW-82
title: Write to a reader's flash from a browser, on the emulated chip
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T19:35:41Z'
updated_date: '2026-12-29T19:36:35Z'
field_updated_at:
  status: '2026-12-29T19:36:00.433Z'
  assignee: '2026-12-29T19:36:00.433Z'
  content: '2026-12-29T19:36:35.858Z'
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
- [ ] #6 The page refuses every write unless the flash carries the test's mark at a fixed place, which no reader has. Without the mark nothing is sent
- [ ] #7 A file written to 0x0 is there to the last byte, with its header unchanged
- [ ] #8 The regions of the loader and of the table are written too, and cut
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A failing test in tests/browser for each criterion. 2. The test's flash image carries a mark. The writer reads it first, and the guard's write mode opens only after that, for ranges that are fixed before the first write. Never an erase of the whole chip. Off without a switch. 3. writer.js beside reader.js, with a page and a start of its own: the reading page stays unable to write. One piece, then the chip's MD5, and a stop at the first difference. 4. Cuts: during an erase, in a piece and between two, also in the loader and the table. The MD5 is asked again after the page came back. 5. Under Node with the emulated chip, then in both browsers in the Linux VM. 6. The proof says which way was proven, plain or compressed, and what it does not show: a reader, a cable, the time of a real erase. 7. The tests without an emulator join the tools check.
<!-- SECTION:PLAN:END -->
