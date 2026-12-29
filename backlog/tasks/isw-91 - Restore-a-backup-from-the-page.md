---
id: ISW-91
title: Restore a backup from the page
status: To Do
assignee: []
created_date: '2026-12-29T22:09:40Z'
updated_date: '2026-12-29T23:45:26Z'
field_updated_at:
  content: '2026-12-29T23:45:26.448Z'
labels:
  - phase-4
  - US2
milestone: 002-web-installer
dependencies:
  - ISW-87
  - ISW-90
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 77000
workflow_history:
  - at: '2026-12-29T22:09:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The objects Plan and Work in installer/web for restore, web/reader/ for the write, and web/page/. Behind `untried` until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A backup of the page or the command line is restored, and the flash equals it
- [ ] #2 A backup of another reader is refused, and so is one that holds a half install
- [ ] #3 A loader that is damaged is written again through the download mode
- [ ] #4 A cut at each write is finished by the same page opened anew (FR-012)
- [ ] #5 The guard opens once, after the typed yes, for the ranges of the list (FR-008)
- [ ] #6 The page and the command line write the same bytes (SC-003)
- [ ] #7 At the end the page says how to restart by hand (FR-014)
- [ ] #8 It passes in Chromium and in Firefox against the emulated chip
- [ ] #9 After a cut the page joins a stub that still runs, waits before its first question, and names the way without USB: cable off, press Power, connect again
- [ ] #10 What the page tells an owner whose reader it refused, or left in download mode, says how to get it going again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Before it is built, ask the maintainer about contracts/rules-for-the-page.md: a row for the address of the reader and one for ready before the first write, so that the page cannot leave out either check. A row should also say what the page may do before it answers done: how often it tries a piece again, and that the chip's own sum of the whole range was right. And whether an ask carries bytes or names a source and a range in it. The same bytes in #6 are those of the flash afterwards: the command line writes all 16 MB in one call, and the page in pieces.

The loader does not say of which commit it is. Before the page writes it, a build on a computer has to refuse a loader that is not of its tree. tests/emulator/built.py knows how to see that.
<!-- SECTION:NOTES:END -->
