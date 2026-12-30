---
id: ISW-106
title: Try the update of the stock firmware under inkswitch
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:18:28Z'
updated_date: '2026-12-30T04:45:42Z'
field_updated_at:
  status: '2026-12-30T04:45:42.883Z'
  assignee: '2026-12-30T03:49:00.105Z'
  content: '2026-12-30T04:45:42.883Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-84
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 92000
workflow_history:
  - at: '2026-12-29T22:18:31Z'
    status: To Do
  - at: '2026-12-30T03:49:00Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T04:45:42Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the emulator, without a network: the update that the stock firmware makes to itself, started from either slot. The page tells owners what it does to the other firmware (FR-020), and until then says that it is not known. No image is committed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What it writes, to which slot, and what the menu shows afterwards is written down in docs/proofs, or why it could not be tried without the maker's server
- [x] #2 profiles/releases.toml says what was seen
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
docs/proofs/stock-update-in-the-emulator.md has the runs. The update from the card and a system font both write the other slot. The update over Wi-Fi needs the maker's server and was not tried.
<!-- SECTION:NOTES:END -->
