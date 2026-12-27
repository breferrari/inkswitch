---
id: ISW-18
title: Make the installer check a reader and refuse what it must
status: To Do
assignee: []
created_date: '2026-12-27T22:54:20Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.414Z'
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
ordinal: 18000
workflow_history:
  - at: '2026-12-27T22:54:22Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/: 'inkswitch check' and the refusals of contracts/installer-cli.md. Reads chip, security state including the USB and download-mode fuses, table and slots, through a fixed list of esptool commands. Tests against recorded answers of a reader, no hardware. The fixed list is the only way to esptool, and holds no command that writes a fuse (FR-010, FR-012).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tests cover an unknown table, a set security bit, and a reader that is not found
- [ ] #2 A test fails if the list of allowed esptool commands gains one that can write a fuse
<!-- AC:END -->
