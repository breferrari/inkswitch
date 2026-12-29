---
id: ISW-11
title: Read a reader's whole flash in a browser
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:04Z'
updated_date: '2026-12-29T18:55:21Z'
field_updated_at:
  status: '2026-12-29T18:28:16.289Z'
  assignee: '2026-12-29T18:11:47.883Z'
  content: '2026-12-29T18:55:21.700Z'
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
  - at: '2026-12-29T18:28:16Z'
    from: In Progress
    status: To verify
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P7, for the web installer that follows as the next feature. On the reader: read 0 to 16 MB with esptool-js in Chrome and in Firefox, compare with the file of P1. Result in docs/proofs/p7-browser-read.md: time, failures, what was needed to make it work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The note says for each browser whether a full read equals the file of P1, and how long it took
- [x] #2 It names what a web installer has to do differently from the library's own read, if anything
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
A page in tests/browser with esptool-js 0.8.1, fixed by its lock file. It reads in pieces of 256 KB, in two ways, and compares with the chip's own MD5 and with a file. All commands go through one list of what may pass, so it cannot write the flash. Tested first against an emulated chip, with planted faults. Then the owner reads their reader with it, in Chrome and in Firefox.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
docs/proofs/p7-browser-read.md has what was seen and how to try it. Criterion 2: six things that a web installer has to do itself.

To try for criterion 1, with the owner's yes: Chrome and Firefox on the computer, the page of tests/browser, a read in both ways in each. The file of P1 is from before inkswitch was installed, so a read today cannot equal it. What is compared instead is the chip's own MD5 in the same connection, and a backup by the command line made right before. Whether the criterion is changed to say so is the maintainer's.

The library reads the revision of an ESP32-S3 at an address of the older ESP32, and the emulated chip crashes there. Whether to report that to its project is the maintainer's.

tests/browser/usb_port.py puts the emulated chip behind a USB serial port of Linux. Chromium 156 and Firefox 162 opened it with their own code and read all 16 MB through it, equal to the last byte. What is left for the reader is in the note: the restarts, a real cable, and a browser on macOS.
<!-- SECTION:NOTES:END -->
