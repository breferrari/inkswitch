---
id: ISW-63
title: Shape the first release
status: To Do
assignee: []
created_date: '2026-12-28T23:30:49Z'
updated_date: '2026-12-29T00:21:42Z'
field_updated_at:
  content: '2026-12-29T00:21:42.506Z'
labels:
  - waits
dependencies: []
ordinal: 56000
workflow_history:
  - at: '2026-12-28T23:30:53Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for the maintainer, who decides about releases. The commands that write are behind a switch, and nobody but the maintainer has a build. To settle: what has to be true before install is in a build for others, on how many readers it was tried, what is published and signed, and how somebody gets help.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From decision-12: the source archives that GitHub makes for a tag do not hold the files of a submodule. A release needs an archive of its own with those of menu/freeink/sdk, or a line beside the download that says so.
<!-- SECTION:NOTES:END -->
