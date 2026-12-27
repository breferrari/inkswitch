---
id: ISW-4
title: Set up the two firmware projects, the shared code and the checks
status: To Do
assignee: []
created_date: '2026-12-27T22:53:47Z'
updated_date: '2026-12-27T22:58:19Z'
field_updated_at:
  content: '2026-12-27T22:58:19.621Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 4000
workflow_history:
  - at: '2026-12-27T22:53:49Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create bootloader/, menu/, common/, installer/core, installer/cli and profiles/ as plan.md lays them out, with ESP-IDF v5.5.x and the Rust toolchain pinned, and a CI run. installer/core also builds for wasm32. Fill the Checks section of AGENTS.md with the commands and the rules for code. Purpose: everything after builds on it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An empty loader and an empty menu app build in CI
- [ ] #2 A test in common/ and one in installer/ run on a computer and in CI
- [ ] #3 AGENTS.md names the checks, and its Checks heading is kept
<!-- AC:END -->
