---
id: ISW-22
title: Write the guide from zero and what each firmware's update does
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:30Z'
updated_date: '2026-12-29T16:46:37Z'
field_updated_at:
  status: '2026-12-29T16:46:37.246Z'
  assignee: '2026-12-29T16:24:38.813Z'
  content: '2026-12-29T16:46:37.246Z'
labels:
  - phase-5
milestone: 001-boot-menu
dependencies:
  - ISW-21
  - ISW-17
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 22000
workflow_history:
  - at: '2026-12-27T22:54:32Z'
    status: To Do
  - at: '2026-12-29T16:24:38Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T16:46:37Z'
    from: In Progress
    status: To verify
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
README and docs/: from one firmware to two by the README alone, what was seen on which reader, and for each hosted firmware what its update does (SC-001, FR-018, Principle VI).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Somebody who has not seen inkswitch goes from one firmware to two with the README alone
- [x] #2 Each claim about a reader names the model, firmware and version, or is marked unverified
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
A page from one firmware to two, with the way back first and what was tried where. A page on what an update of CrossPoint, CrossInk and HA Paper writes, read in their source. One link in the README. The commands of the page are run as written on an emulated reader. No objection from mind and inkslate, 2026-12-29.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What an install changes and every way back is ISW-58. What two firmwares do to each other's settings is ISW-55.

docs/from-one-firmware-to-two.md and docs/updates.md, with one link in the README. The page's inkswitch commands and its build steps were run as written: docs/proofs/install-through-esptool.md. To try for criterion 1: somebody who has not seen inkswitch, with an X4 Pro, follows the page alone, and what stopped them is written down. Until a release has the two built files (ISW-63), that has to be somebody who builds software.
<!-- SECTION:NOTES:END -->
