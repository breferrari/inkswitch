---
id: ISW-64
title: Shape support for a second reader model
status: To Do
assignee: []
created_date: '2026-12-28T23:30:55Z'
updated_date: '2026-12-29T00:17:42Z'
field_updated_at:
  content: '2026-12-29T00:17:42.950Z'
labels:
  - waits
dependencies: []
ordinal: 57000
workflow_history:
  - at: '2026-12-28T23:30:59Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a second reader, or somebody who has one. The Xteink X3 has 16 MB of flash too, but an ESP32-C3, so it needs a loader build of its own, and its own pins and panel. Free-Ink has board profiles for many readers. To settle: what is shared, what is per chip and per model, and who can try it on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-53: menu/freeink/CMakeLists.txt takes the Free-Ink profile of the one reader by its path, with no way to name another. The SDK's UC8279 driver takes a second buffer of 48 KB for grey: the panel's code uses 110 KB of the heap with it.
<!-- SECTION:NOTES:END -->
