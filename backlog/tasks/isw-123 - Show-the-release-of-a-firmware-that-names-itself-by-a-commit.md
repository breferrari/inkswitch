---
id: ISW-123
title: Show the release of a firmware that names itself by a commit
status: To Do
assignee: []
created_date: '2026-12-31T11:34:16Z'
labels: []
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 107000
workflow_history:
  - at: '2026-12-31T11:34:18Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on a reader on 2026-12-31: the page shows 87a73a0e-dirty as the version of a firmware whose release is 26102901. The text is what the image itself says. Where the checksum of the image in the slot is that of a known release, show the number of that release (web/page/overview, profiles/releases.toml).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A slot that holds a known release shows the number of that release
- [ ] #2 Any other image shows what it says itself, as now
<!-- AC:END -->
