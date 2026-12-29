---
id: ISW-70
title: Give the loader and the menu app a number for what they share
status: To Do
assignee: []
created_date: '2026-12-29T10:38:21Z'
updated_date: '2026-12-29T15:05:49Z'
field_updated_at:
  content: '2026-12-29T15:05:49.941Z'
labels:
  - waits
milestone: 001-boot-menu
dependencies: []
ordinal: 61000
workflow_history:
  - at: '2026-12-29T10:38:25Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a change of what the loader and the menu app share: otadata's use, the word in the register that counts crashes, or the record. A cut in an update leaves the earlier loader with the new menu app. Today both know the same, and update.py starts such pairs. Once a released build and a later one differ there, a pair could do the wrong thing without a word. A number in both parts lets the menu app and the installer see it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both parts carry the number, and check reads it from a flash
- [ ] #2 The menu app says so when the loader's number is another one, and still starts a firmware
- [ ] #3 update.py starts a pair with two numbers, in both orders
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of PR 63: the number has to cover the partition table that a part expects too. A build has two files and no table, so update takes on trust that they work under the one on the reader. Today both find every place through that table. A part with an address or a size of its own would be written without a word, and fail on the reader.

What may be mixed is also a question of the record, between the menu app and the installer: ISW-56 put a hash behind it without a new version, so that earlier builds still read it, and ISW-77 is about a later version.
<!-- SECTION:NOTES:END -->
