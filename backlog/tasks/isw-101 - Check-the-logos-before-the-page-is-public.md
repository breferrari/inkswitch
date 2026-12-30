---
id: ISW-101
title: Check the logos before the page is public
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:10:11Z'
updated_date: '2026-12-30T05:01:01Z'
field_updated_at:
  status: '2026-12-30T05:01:01.457Z'
  assignee: '2026-12-30T04:52:57.456Z'
  content: '2026-12-30T05:01:01.457Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies:
  - ISW-85
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 87000
workflow_history:
  - at: '2026-12-29T22:10:13Z'
    status: To Do
  - at: '2026-12-30T04:52:57Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T05:01:01Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
profiles/models.toml and profiles/releases.toml hold where each logo came from and what allows its use (FR-027).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each logo comes from its owner, and its use is checked, in one ink too
- [x] #2 One without a clear yes is shown as text
- [x] #3 The page says that names and logos belong to their owners
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The page shows no logo of a brand, so none is shown without a yes: docs/research/2026-12-30-logos.md. No firmware's logo has a clear yes either. CrossPoint's comes nearest, and ISW-96 has what it takes. The page says that names and logos belong to their owners.
<!-- SECTION:NOTES:END -->
