---
id: ISW-80
title: Start a named firmware from the computer
status: To Do
assignee: []
created_date: '2026-12-29T16:02:58Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 68000
workflow_history:
  - at: '2026-12-29T16:03:00Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked by the maintainer on 2026-12-29: can the installer restart the reader with a firmware chosen already? Today a restart from the computer opens the menu, which has the firmware used last marked and starts it after 30 seconds. A command such as inkswitch start 2 could write the choice as the menu app does and restart the reader. Open before it is built: otadata is flash, so principle III asks for a checked backup and a yes even for these few bytes; and the loader opens the menu after a reset over USB, whatever is chosen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer decided whether it is wanted, and how principle III applies to a choice
- [ ] #2 The named firmware starts without a key press, and what the menu shows as used last is right after it
<!-- AC:END -->
