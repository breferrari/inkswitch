---
id: ISW-23
title: Shape the web installer
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:33Z'
updated_date: '2026-12-29T22:11:11Z'
field_updated_at:
  status: '2026-12-29T22:11:11.136Z'
  assignee: '2026-12-29T19:26:08.605Z'
  content: '2026-12-29T22:11:11.136Z'
labels: []
milestone: 002-web-installer
dependencies:
  - ISW-21
  - ISW-11
references:
  - specs/001-boot-menu/contracts/installer-cli.md
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/research.md
documentation:
  - doc-2
decisions:
  - decision-4
  - decision-20
  - decision-21
  - decision-22
  - decision-23
  - decision-24
  - decision-25
ordinal: 23000
workflow_history:
  - at: '2026-12-27T22:54:35Z'
    status: To Do
  - at: '2026-12-29T19:26:08Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T19:36:50Z'
    checked: {ac: [1]}
  - at: '2026-12-29T22:05:58Z'
    checked: {ac: [2]}
  - at: '2026-12-29T22:11:11Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: owners of these readers install from a web page, and the first installer is a program to download. A second front end on installer/core, built for WebAssembly, with an adapter on esptool-js. Starts when the installer's story passes on a reader, and builds on what proof P7 found.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer approved the spec
- [x] #2 The maintainer approved the plan
- [x] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Asked for on 2026-12-29: the page makes it easy to put any firmware into either slot. ISW-48, on the branch of ISW-17, is the same task again. This one stays.

The maintainer's direction, 2026-12-29: inkswitch's own page installs the firmwares, and an owner does not depend on the web installers of others. It is also where a table for the chosen firmwares could be made (ISW-66).

From proof P7: start from the package @espressif/esptool-js, the new name of esptool-js, and give the page its Content-Security-Policy itself. docs/proofs/p7-browser-read.md lists what the page has to do that the library does not. A browser on Linux can be tested with the emulated chip as a USB port.

The page also offers the known firmwares by name (CrossPoint, its nightly, CrossInk, the stock firmware of the model), and begins with a choice of brand and model. Asked for on 2026-12-29.

The maintainer approved the spec on 2026-12-29, with the first answer of the decisions 1 to 4 in it. Where the page is served from is open.
<!-- SECTION:NOTES:END -->
