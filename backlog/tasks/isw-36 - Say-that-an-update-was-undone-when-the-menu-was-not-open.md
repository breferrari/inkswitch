---
id: ISW-36
title: Say that an update was undone when the menu was not open
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T11:40:37Z'
updated_date: '2026-12-28T17:02:22Z'
field_updated_at:
  status: '2026-12-28T17:00:26.533Z'
  assignee: '2026-12-28T17:00:26.533Z'
  content: '2026-12-28T17:02:22.305Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 33000
workflow_history:
  - at: '2026-12-28T11:40:39Z'
    status: To Do
  - at: '2026-12-28T17:00:26Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the review of ISW-31. An update that crashes at its first start restarts by itself. The loader undoes it and starts the firmware from before, and the owner sees no word of it, then or later. The same holds for a firmware that rejects its own update. Both leave a trace: an entry of otadata that does not count, with a higher sequence than the one that does. The trace stays until otadata is written again, so the menu has to remember that it said so, or it repeats itself at every opening.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the menu opens next after such an update, it says so once
- [ ] #2 The emulator has a case for it, and one where the menu opens again and does not repeat it
<!-- AC:END -->
