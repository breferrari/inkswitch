---
id: ISW-85
title: Put the page together from plain files
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:06Z'
updated_date: '2026-12-29T22:58:39Z'
field_updated_at:
  content: '2026-12-29T22:18:40.697Z'
  status: '2026-12-29T22:58:39.722Z'
  assignee: '2026-12-29T22:58:39.722Z'
labels:
  - phase-1
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 71000
workflow_history:
  - at: '2026-12-29T22:09:08Z'
    status: To Do
  - at: '2026-12-29T22:58:39Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/index.html, web/style.css, web/page/, web/build.mjs, and the crate installer/web that gives installer/core to the page. The look is that of the approved draft. Follows decision-22. Puts the loader and the menu app of the same commit into the page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `node web/build.mjs` makes one folder that works from any static server
- [ ] #2 The page shows its version, commit and the hashes of the loader and the menu app, and they equal those of the command line (FR-024)
- [ ] #3 The policy allows its own files and api.github.com and nothing else, each script is fixed by its hash, and a test shows that a changed one does not run (FR-022)
- [ ] #4 A browser without a serial port gets told at once, with the command line named (FR-025)
- [ ] #5 No model and no firmware is named in the logic, held by a test (FR-003, principle V)
- [ ] #6 CI builds the page and runs its tests
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The clickable draft of the page lives outside the repository. This task brings its look in.
<!-- SECTION:NOTES:END -->
