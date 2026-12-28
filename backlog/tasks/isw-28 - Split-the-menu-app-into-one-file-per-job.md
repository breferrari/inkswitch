---
id: ISW-28
title: Split the menu app into one file per job
status: Done
assignee: []
created_date: '2026-12-28T09:53:08Z'
updated_date: '2026-12-28T10:04:37Z'
field_updated_at:
  status: '2026-12-28T10:04:33.178Z'
  assignee: '2026-12-28T10:04:37.855Z'
  content: '2026-12-28T10:04:33.178Z'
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
  - at: '2026-12-28T10:04:33Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: panel.c holds the wires, the question to the panel and the sequences of three controllers. menu_main.c holds the keys, the record, the slots, the sleep and the flow. Give each its own file, so that another controller is one new file and one line in a list, and group the files in folders: in menu/main the panel with its controllers, and the screen with its font. Look at common/, profiles/ and tests/emulator/ too, and group where it fits. Nothing the owner sees changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each controller has a file of its own behind one interface, and the wires are in another
- [x] #2 Keys, and the record with the slots, are out of menu_main.c, which keeps the flow
- [x] #3 The emulator's cases and pictures pass unchanged, and the menu app still fits its partition
- [x] #4 Files that belong together are in folders, and the README's table and every path in the documents, the builds and CI follow
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Went further than the menu app, at the maintainer's request for the whole codebase, after four reviews of it. What the reader is sent did not change: the old and the new panel driver were run on a computer with stand-in hardware, and every pin, wait and byte was the same for the three controllers and for an unknown one, with no, one and three pictures. The pictures in the emulator are the same too. All 12 cases of run.py and 14 of keys.py pass.

keys.py now compares the choice in the record too. It only looked whether there was a record.

The loader is 20208 bytes, from 22,384: ESP-IDF's own log is off in it, except warnings. The menu app is 216496 of 253,952, from 233,440: it uses the small printf of the ROM.

Left out, with the reason: one table format for the shipped table too, because the check would then refuse by partition types that were not read from the reader for this; fewer starts of esptool in check and backup, because it changes what is asked of a reader; common/ in folders, because its files are few.
<!-- SECTION:NOTES:END -->
