---
id: ISW-57
title: Bring a newer inkswitch onto a reader that has one
status: To Do
assignee: []
created_date: '2026-12-28T23:30:16Z'
updated_date: '2026-12-29T10:19:17Z'
field_updated_at:
  content: '2026-12-29T10:19:17.299Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 50000
workflow_history:
  - at: '2026-12-28T23:30:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today a newer loader or menu app gets onto a reader only by restore and install. That puts nvs and littlefs back to the day of the backup. An owner needs one command that writes the new menu app and loader and leaves the firmwares, their settings and the record as they are. If the table changed too, it says so and names the way. The contract of the command is a change of the spec, so the maintainer approves it first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the command and its contract
- [ ] #2 In the emulator, each cut leaves a reader that starts, or that the same command brings back
- [ ] #3 Both slots, nvs, littlefs, otadata and the record are the same before and after
- [ ] #4 On a reader, the menu is the new one and both firmwares start
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done once by hand on 2026-12-29, with esptool: backup, menu app, loader, compare. In docs/proofs/two-firmwares-on-a-reader.md.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T10:19:17Z

> Is this the command? inkswitch update --build <folder> --backup <new file>. It makes a full backup and compares it with the chip, says which of the two parts differ from the build, and waits for the yes. It writes the menu app first and the loader last, compares each with the chip, and writes nothing else. If both parts are the build's already, it says so and writes nothing. An older build is allowed, as the way back. After a cut the same command goes on, with the backup of the first run. It refuses a reader without inkswitch, and one with another table: there it names restore and install. Options: (a) as written, recommended; (b) without the backup of its own, which is quicker by about a minute and a half and needs a change of principle III; (c) another name.
<!-- SECTION:QUESTIONS:END -->
