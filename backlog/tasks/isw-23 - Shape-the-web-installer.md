---
id: ISW-23
title: Shape the web installer
status: To Do
assignee: []
created_date: '2026-12-27T22:54:33Z'
updated_date: '2026-12-28T23:31:16Z'
field_updated_at:
  content: '2026-12-28T23:31:16.981Z'
labels: []
dependencies:
  - ISW-21
  - ISW-11
references:
  - specs/001-boot-menu/contracts/installer-cli.md
decisions:
  - decision-4
ordinal: 23000
workflow_history:
  - at: '2026-12-27T22:54:35Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: owners of these readers install from a web page, and the first installer is a program to download. A second front end on installer/core, built for WebAssembly, with an adapter on esptool-js. Starts when the installer's story passes on a reader, and builds on what proof P7 found.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Asked for on 2026-12-29: the page makes it easy to put any firmware into either slot. ISW-48, on the branch of ISW-17, is the same task again. This one stays.
<!-- SECTION:NOTES:END -->
