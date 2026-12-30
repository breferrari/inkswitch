---
id: ISW-106
title: Try the update of the stock firmware under inkswitch
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:18:28Z'
updated_date: '2026-12-30T03:49:00Z'
field_updated_at:
  status: '2026-12-30T03:49:00.105Z'
  assignee: '2026-12-30T03:49:00.105Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the emulator, without a network: the update that the stock firmware makes to itself, started from either slot. The page tells owners what it does to the other firmware (FR-020), and until then says that it is not known. No image is committed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What it writes, to which slot, and what the menu shows afterwards is written down in docs/proofs, or why it could not be tried without the maker's server
- [ ] #2 profiles/releases.toml says what was seen
<!-- AC:END -->
