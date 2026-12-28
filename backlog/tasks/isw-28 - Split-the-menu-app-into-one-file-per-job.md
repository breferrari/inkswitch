---
id: ISW-28
title: Split the menu app into one file per job
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T09:53:08Z'
updated_date: '2026-12-28T09:57:16Z'
field_updated_at:
  content: '2026-12-28T09:53:19.471Z'
  status: '2026-12-28T09:57:16.394Z'
  assignee: '2026-12-28T09:57:16.394Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 27000
workflow_history:
  - at: '2026-12-28T09:53:10Z'
    status: To Do
  - at: '2026-12-28T09:57:16Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: panel.c holds the wires, the question to the panel and the sequences of three controllers. menu_main.c holds the keys, the record, the slots, the sleep and the flow. Give each its own file, so that another controller is one new file and one line in a list, and group the files in folders: in menu/main the panel with its controllers, and the screen with its font. Look at common/, profiles/ and tests/emulator/ too, and group where it fits. Nothing the owner sees changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each controller has a file of its own behind one interface, and the wires are in another
- [ ] #2 Keys, and the record with the slots, are out of menu_main.c, which keeps the flow
- [ ] #3 The emulator's cases and pictures pass unchanged, and the menu app still fits its partition
- [ ] #4 Files that belong together are in folders, and the README's table and every path in the documents, the builds and CI follow
<!-- AC:END -->
