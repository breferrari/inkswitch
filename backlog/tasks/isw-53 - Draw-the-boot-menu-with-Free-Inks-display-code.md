---
id: ISW-53
title: Draw the boot menu with Free-Ink's display code
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:29:54Z'
updated_date: '2026-12-28T23:43:27Z'
field_updated_at:
  content: '2026-12-28T23:35:24.111Z'
  status: '2026-12-28T23:43:27.334Z'
  assignee: '2026-12-28T23:43:27.334Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - docs/research/2026-12-28-freeink-and-dessen.md
ordinal: 46000
workflow_history:
  - at: '2026-12-28T23:29:58Z'
    status: To Do
  - at: '2026-12-28T23:43:27Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The menu's panel code is a port of parts of freeink-sdk, made by hand. Use the SDK's display code instead, pinned to one commit, with its licence notice, so that its panel drivers are kept up by others. Its driver for the UC panels keeps a voltage in NVS, which belongs to the hosted firmwares: the menu leaves that out. Keys and card stay ours. The loader does not change. Facts: docs/research/2026-12-28-freeink-and-dessen.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The menu app fits its partition, and the task names its size
- [ ] #2 In the emulator keys.py passes, and the pictures are those of the menu before, or each difference is named
- [ ] #3 A test shows that the menu writes nothing to nvs
- [ ] #4 On a reader, the menu opens and starts both firmwares
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Licence and notices of the pinned commit go where the others are. The size counts C++ and its runtime.
<!-- SECTION:NOTES:END -->
