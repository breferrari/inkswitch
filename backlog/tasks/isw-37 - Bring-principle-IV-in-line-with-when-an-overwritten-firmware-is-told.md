---
id: ISW-37
title: Bring principle IV in line with when an overwritten firmware is told
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:17:11Z'
updated_date: '2026-12-28T12:17:28Z'
field_updated_at:
  status: '2026-12-28T12:17:28.752Z'
  assignee: '2026-12-28T12:17:28.752Z'
  content: '2026-12-28T12:17:28.752Z'
labels: []
dependencies: []
decisions:
  - decision-10
ordinal: 34000
workflow_history:
  - at: '2026-12-28T12:17:13Z'
    status: To Do
  - at: '2026-12-28T12:17:28Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Principle IV says that damage by an update is noticed at the next start. FR-014 and decision-9 say when the boot menu opens next, because a wake and a restart go past the menu. The maintainer said yes to changing the principle on 2026-12-28, and to keeping install out of the default build until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Principle IV says when the boot menu opens next, with a new version
- [x] #2 The ruling on install is a decision
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The maintainer said yes to both on 2026-12-28. The meaning of principle IV changed, so by the constitution's own rule it is a major version.
<!-- SECTION:NOTES:END -->
