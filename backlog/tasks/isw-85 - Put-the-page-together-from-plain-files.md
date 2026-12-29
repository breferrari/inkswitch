---
id: ISW-85
title: Put the page together from plain files
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:06Z'
updated_date: '2026-12-29T23:33:40Z'
field_updated_at:
  status: '2026-12-29T23:31:28.120Z'
  assignee: '2026-12-29T22:58:39.722Z'
  content: '2026-12-29T23:33:40.038Z'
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
  - at: '2026-12-29T23:16:49Z'
    checked: {ac: [1, 2, 3, 4, 5]}
  - at: '2026-12-29T23:31:28Z'
    from: In Progress
    status: Done
    checked: {ac: [6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/index.html, web/style.css, web/page/, web/build.mjs, and the crate installer/web that gives installer/core to the page. The look is that of the approved draft. Follows decision-22. Puts the loader and the menu app of the same commit into the page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `node web/build.mjs` makes one folder that works from any static server
- [x] #2 The page shows its version, commit and the hashes of the loader and the menu app, and they equal those of the command line (FR-024)
- [x] #3 The policy allows its own files and api.github.com and nothing else, each script is fixed by its hash, and a test shows that a changed one does not run (FR-022)
- [x] #4 A browser without a serial port gets told at once, with the command line named (FR-025)
- [x] #5 No model and no firmware is named in the logic, held by a test (FR-003, principle V)
- [x] #6 CI builds the page and runs its tests
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Try in both browsers whether a changed module is refused. 2. The crate installer/web with the data. 3. build.mjs with hashes and the policy. 4. The frame of the page with the drawn reader. 5. Tests in Chromium and Firefox, and a CI job.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The clickable draft of the page lives outside the repository. This task brings its look in.

#1: the tests serve web/build from a plain static server. #2: a test compares the sums on the page with the files. The page offers the same two files, bootloader.bin and inkswitch_menu.bin, that the command line takes with --build. #3: a test changes each script, the WebAssembly and the style in turn, in Chromium and Firefox. Neither runs a changed one, nor a module that comes without its hash. #4: a test takes the serial port away. #5: web/test/names.test.mjs reads the names from profiles/. The logos of the draft wait for ISW-101, because models.toml gives none yet.

What #2 means: the sums on the page are those of the two files that it offers, and the command line takes those files with --build. The command line prints no sums. The loader does not say of which commit it is, so the build holds only the menu app to it and says so. In CI both come from one job.
<!-- SECTION:NOTES:END -->
