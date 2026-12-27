---
id: ISW-18
title: Make the installer check a reader and refuse what it must
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:20Z'
<<<<<<< HEAD
updated_date: '2026-12-27T23:43:26Z'
||||||| 05d07f8
updated_date: '2026-12-27T22:58:23Z'
=======
updated_date: '2026-12-27T23:42:57Z'
>>>>>>> origin/isw-13
field_updated_at:
<<<<<<< HEAD
  content: '2026-12-27T22:58:23.260Z'
  status: '2026-12-27T23:43:26.347Z'
  assignee: '2026-12-27T23:43:26.347Z'
||||||| 05d07f8
  content: '2026-12-27T22:58:23.260Z'
=======
  content: '2026-12-27T23:42:57.199Z'
>>>>>>> origin/isw-13
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-4
  - ISW-6
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 18000
workflow_history:
  - at: '2026-12-27T22:54:22Z'
    status: To Do
  - at: '2026-12-27T23:43:26Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'inkswitch check' and the refusals of contracts/installer-cli.md. The core decides from what a reader answered: chip, security state including the USB and download-mode fuses, table and slots. It has no access to hardware and builds for wasm32. The adapter in installer/cli runs a fixed list of esptool commands, which is the only way to esptool and holds no command that writes a fuse. Tests of the core run against recorded answers of a reader (FR-010, FR-012, decision-4).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tests cover an unknown table, a set security bit, and a reader that is not found
- [ ] #2 A test fails if the list of allowed esptool commands gains one that can write a fuse
- [ ] #3 installer/core builds for wasm32 in CI, and has no dependency that touches a serial port or a file
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-13 and its review: installer/core reads the same formats in Rust and has to give the answers in common/testdata/images.txt and tables.txt. It also checks the table's own MD5, which the C code leaves to ESP-IDF, because the installer decides writes from a table. A carried SHA-256 is not proof of the bytes: a damaged image keeps it.
<!-- SECTION:NOTES:END -->
