---
id: ISW-121
title: Let the owner skip the backup
status: To Do
assignee: []
created_date: '2026-12-31T11:34:11Z'
updated_date: '2026-12-31T13:07:13Z'
field_updated_at:
  content: '2026-12-31T13:07:13.476Z'
labels: []
milestone: 002-web-installer
dependencies:
  - ISW-127
references:
  - specs/001-boot-menu/spec.md
  - specs/002-web-installer/spec.md
decisions:
  - decision-27
ordinal: 105000
workflow_history:
  - at: '2026-12-31T11:34:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked for by the maintainer on 2026-12-31, for somebody who builds a firmware and writes it many times a day. One checkbox on the page, off at each visit, and one option on the command line. No conditions and no comparing with an earlier backup. The button of the page then says that it goes without a backup. decision-27 and FR-007 have the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the box ticked the page writes without reading the whole flash first, and without it a backup is made as before (principle III)
- [ ] #2 After a cut the same browser finishes the work from what it kept, on the emulated chip
- [ ] #3 The command line has an option for the same, which its contract names
- [ ] #4 The time of a write with and without a backup is written down
- [ ] #5 The checkbox Skip the backup stands right above the main button, and is not inside anything that is folded
- [ ] #6 The box is off at each visit, and the button that begins the work says that it goes without a backup
- [ ] #7 After a skipped backup and a cut, another browser says that it cannot finish, and names the maker's full firmware, written whole. That way was tried on the emulated chip
- [ ] #8 FR-008 of spec 001 and installer-cli.md have the choice of the command line
<!-- AC:END -->
