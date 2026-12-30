---
id: ISW-88
title: Pick the reader, connect, and stop at a wrong one
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:30Z'
updated_date: '2026-12-30T00:45:11Z'
field_updated_at:
  status: '2026-12-30T00:45:11.772Z'
  assignee: '2026-12-29T23:48:47.395Z'
  content: '2026-12-30T00:45:11.772Z'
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
  - at: '2026-12-30T00:45:11Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ for the picker and the model question, web/reader/ from tests/browser, and the object Check in installer/web. The port's window needs a click of its own. Builds on ISW-82.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A model without support can be seen and not picked, and leads to no connection (FR-005)
- [x] #2 Any other answer than X4 Pro to the model question stays on that step, says why, and offers no way on (FR-004)
- [x] #3 The recorded table of the BOOX Picco, picked as an X4 Pro, stops at connect, is told to be another reader, and nothing is written
- [x] #4 The locks of the chip are read first, and a closed one, or one that cannot be read, stops before any write (FR-028)
- [x] #5 A newer inkswitch, table or record than the page knows stops all but the read (FR-029)
- [x] #6 All commands go through one guard, and its test tries each one that is not on the list (FR-006)
- [x] #7 It passes in Chromium and in Firefox against the emulated chip
- [x] #8 A slot that holds a release for another model, by its checksum in the project's list, stops the page at connect
- [x] #9 Where a slot or a file is compared with what was seen, a file with a seen version and another SHA-256 is not called seen (ISW-84)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence, by criterion. web/test runs the built page with a made chip on its port. #1, #2: connect.test.mjs and steps.test.mjs. #3: connect.test.mjs, installer/cli/tests/page.rs, and emulated_page_test.mjs on the emulated chip. The table is the public one of another project, read from a retail unit. One read from a unit by us stays open. #4: connect.test.mjs has secure boot on, USB download off, a fuse that is refused, and secure download mode. The first question is the one for the locks. #5: connect.test.mjs with a record of a later version, and page.rs. The page then says where the newest one is. #6: guard_test.mjs, each of 256 commands, and the question for the flash's id byte for byte as esptool 5.7.0 sends it. boundaries.test.mjs: only web/reader/reader.js has the port. #7: emulated_page_test.mjs in Chromium. And on 2026-12-30 by hand in Chromium 156 and Firefox 162 on Linux, with usb_port.py giving the emulated chip as a USB port and the browser's own list of ports: Chromium with a reader as sold, Firefox with the table of #3, where the flash was compared and had no change. #8: connect.test.mjs and data.rs. #9: data.rs, by the sum and not the version.

Found while building: the library's own read of a register gives 0 when the chip refuses it, and 0 in a fuse means open. The page asks through guard.js, which takes a refusal as a refusal.

Not seen: a reader. ISW-92 tries it. What tells an X4C from an X4 Pro over the cable is ISW-105.
<!-- SECTION:NOTES:END -->
