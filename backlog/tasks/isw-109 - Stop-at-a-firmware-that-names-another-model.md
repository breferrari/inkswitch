---
id: ISW-109
title: Stop at a firmware that names another model
status: To Do
assignee: []
created_date: '2026-12-30T03:47:51Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-89
references:
  - specs/002-web-installer/spec.md
  - docs/research/2026-12-30-x4c-and-x4-pro.md
documentation:
  - doc-2
ordinal: 95000
workflow_history:
  - at: '2026-12-30T03:47:54Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For FR-004 and "Connect" in plan.md. The page finds a firmware for another model today by the checksum of a release on GitHub. Xteink's firmware, CrossPoint's nightly and its forks are not in that list, but carry a mark with the model they were built for. The marks are data in profiles/models.toml, the search is in installer/core, and no model is named elsewhere (principle V). The slots are read whole already. The question about the reader stays: a mark tells about the firmware and not about the reader. What the command line prints does not change without the maintainer's yes. Checked against the note in docs/research.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A slot whose firmware has the mark of another known model stops the page, and it says which slot and which model
- [ ] #2 A firmware without a mark, or with the mark of the chosen model, changes nothing, and the page does not call it proof
- [ ] #3 A mark that lies across two pieces of the read is found
- [ ] #4 The marks are data, with where each was seen
<!-- AC:END -->
