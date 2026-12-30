---
id: ISW-104
title: Try the set-up of the page on a reader
status: To Do
assignee: []
created_date: '2026-12-29T22:10:20Z'
updated_date: '2026-12-30T02:34:35Z'
field_updated_at:
  content: '2026-12-30T02:34:35.499Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies:
  - ISW-98
  - ISW-99
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 90000
workflow_history:
  - at: '2026-12-29T22:10:23Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For the maintainer, with their own yes for each step and a fresh backup first. The order is in specs/002-web-installer/quickstart.md, "On a reader".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One new firmware beside the old one was set up from the page
- [ ] #2 Two new ones were set up, and both start from the menu
- [ ] #3 Whether the stock firmware draws after the boot menu on the panel is written down
- [ ] #4 The update from the page was tried
- [ ] #5 Somebody who never used a command line did it by the page alone (SC-001)
- [ ] #6 The normal build offers what was seen to work, and a proof names model, firmware and version (principle VI)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The normal build changes only after the maintainer has seen the proof.

Try the stock firmware 7.6.8 too, if a reader with it is at hand. It is refused from a run in the emulator alone, and it may be what many owners have.
<!-- SECTION:NOTES:END -->
