---
id: ISW-4
title: Set up the two firmware projects, the shared code and the checks
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:53:47Z'
updated_date: '2026-12-27T23:07:12Z'
field_updated_at:
  status: '2026-12-27T23:07:12.443Z'
  assignee: '2026-12-27T23:00:23.804Z'
  content: '2026-12-27T23:07:12.443Z'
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
  - at: '2026-12-27T23:00:23Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:04:16Z'
    checked: {ac: [3]}
  - at: '2026-12-27T23:07:12Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create bootloader/, menu/, common/, installer/core, installer/cli and profiles/ as plan.md lays them out, with ESP-IDF v5.5.x and the Rust toolchain pinned, and a CI run. installer/core also builds for wasm32. Fill the Checks section of AGENTS.md with the commands and the rules for code. Purpose: everything after builds on it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An empty loader and an empty menu app build in CI
- [x] #2 A test in common/ and one in installer/ run on a computer and in CI
- [x] #3 AGENTS.md names the checks, and its Checks heading is kept
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. bootloader/: an ESP-IDF project whose bootloader is the override of the main component, started from ESP-IDF's own bootloader_override example (Apache-2.0, notice kept).
2. menu/: an ESP-IDF app that builds and prints one line.
3. common/: C with a test that runs on a computer.
4. installer/: a Cargo workspace, core and cli, one test each, core also built for wasm32.
5. profiles/xteink-x4-pro.toml from the research, each fact marked unverified.
6. CI: the two ESP-IDF builds in Espressif's image, the C test, the Rust checks, the clean-up test.
7. AGENTS.md: the Checks section.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
CI run on pull request 4: the loader and the menu app build in espressif/idf:v5.5.5 and pass their size checks, the C test and the Rust checks pass on Linux and macOS, the core builds for wasm32.
<!-- SECTION:NOTES:END -->
