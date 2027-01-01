---
id: ISW-121
title: Let the owner skip the backup
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:34:11Z'
updated_date: '2027-01-01T17:15:36Z'
field_updated_at:
  content: '2026-12-31T13:30:53.301Z'
  status: '2027-01-01T17:15:36.304Z'
  assignee: '2027-01-01T17:15:36.304Z'
labels: []
milestone: 002-web-installer
dependencies:
  - ISW-127
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
decisions:
  - decision-27
ordinal: 105000
workflow_history:
  - at: '2026-12-31T11:34:13Z'
    status: To Do
  - at: '2027-01-01T17:15:36Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked for by the maintainer on 2026-12-31, for somebody who builds a firmware and writes it many times a day. One checkbox on the page, off at each visit. No conditions and no comparing with an earlier backup. The button of the page then says that it goes without a backup. decision-27 and FR-007 have the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the box ticked the page writes without reading the whole flash first, and without it a backup is made as before (principle III)
- [ ] #2 After a cut the same browser finishes the work from what it kept, on the emulated chip
- [ ] #3 The time of a write with and without a backup is written down
- [ ] #4 The checkbox Skip the backup stands right above the main button, and is not inside anything that is folded
- [ ] #5 The box is off at each visit, and the button that begins the work says that it goes without a backup
<!-- AC:END -->
