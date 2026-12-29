---
id: ISW-75
title: Decide whether update and restore get --yes
status: To Do
assignee: []
created_date: '2026-12-29T13:55:20Z'
updated_date: '2026-12-29T15:27:24Z'
field_updated_at:
  content: '2026-12-29T15:27:24.971Z'
labels: []
dependencies: []
ordinal: 65000
workflow_history:
  - at: '2026-12-29T13:55:23Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The contract says that the commands that write have no --yes before they were tried on a reader. update and restore were tried on 2026-12-29 and have none. --yes gives the owner's yes in a script, so principle III is touched, and the maintainer decides.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer decided, and the contract says what holds
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To weigh: a flag in a line that was copied from a page or a script looks the same as one that the owner typed. The typed yes comes after the program said what it will write. If --yes comes, it could take something that only this run knows, such as the end of the new backup's sum, or be taken only when the input is no terminal. The case for it is a script for many readers. A web installer has its own button.

install and add are in the normal build since ISW-78, so the question is the same for them.
<!-- SECTION:NOTES:END -->
