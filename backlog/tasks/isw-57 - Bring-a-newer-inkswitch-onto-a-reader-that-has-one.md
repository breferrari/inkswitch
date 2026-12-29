---
id: ISW-57
title: Bring a newer inkswitch onto a reader that has one
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:16Z'
updated_date: '2026-12-29T13:24:44Z'
field_updated_at:
  status: '2026-12-29T13:24:44.746Z'
  assignee: '2026-12-29T10:20:33.300Z'
  content: '2026-12-29T13:24:44.747Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 50000
workflow_history:
  - at: '2026-12-28T23:30:20Z'
    status: To Do
  - at: '2026-12-29T10:20:33Z'
    from: To Do
    status: In Progress
    checked: {ac: [1]}
  - at: '2026-12-29T11:03:33Z'
    checked: {ac: [2, 3]}
  - at: '2026-12-29T11:13:07Z'
    from: In Progress
    status: To verify
  - at: '2026-12-29T13:24:44Z'
    from: To verify
    status: Done
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today a newer loader or menu app gets onto a reader only by restore and install. That puts nvs and littlefs back to the day of the backup. An owner needs one command that writes the new menu app and loader and leaves the firmwares, their settings and the record as they are. If the table changed too, it says so and names the way. The contract of the command is a change of the spec, so the maintainer approves it first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer approved the command and its contract
- [x] #2 In the emulator, each cut leaves a reader that starts, or that the same command brings back
- [x] #3 Both slots, nvs, littlefs, otadata and the record are the same before and after
- [x] #4 On a reader, the menu is the new one and both firmwares start
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Contract: the row for update in installer-cli.md. 2. Core: update.rs plans the two writes from a checked backup and a build, with its refusals; tests first. 3. Command line: backup of its own as add makes it, words, yes, steps, going on after a cut; shares what add and install have. 4. Emulator: update.py cuts the run in each step and compares slots, nvs, littlefs, otadata and record. 5. chip.py runs it through esptool. 6. Documents. A try on a reader is the maintainer's.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done once by hand on 2026-12-29, with esptool: backup, menu app, loader, compare. In docs/proofs/two-firmwares-on-a-reader.md.

check, add and remove still take the maintainer's reader for one with inkswitch, by their source. Neither was run on it since the write of 2026-12-29.

docs/proofs/update-in-the-emulator.md has the runs. Criterion 4 needs a reader and the maintainer's yes for the write: run update with a newer build, look at the menu, and start both firmwares.

Order of the try: first run update with the build that is on the reader already, commit b9fccc6. It has to say that it is there, and make no backup and no write. Then the real one, with a newer build, after a wake was filmed.

Tried on the maintainer's reader on 2026-12-29. First with the build that was on it, read back from the chip: it said that this build is there, and made no backup and no write. Then with the build of 4bf3e47: backup, menu app, loader, each compared with the chip, in 100 seconds. The maintainer then opened the menu and started both firmwares.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T10:19:17Z

> Is this the command? inkswitch update --build <folder> --backup <new file>. It makes a full backup and compares it with the chip, says which of the two parts differ from the build, and waits for the yes. It writes the menu app first and the loader last, compares each with the chip, and writes nothing else. If both parts are the build's already, it says so and writes nothing. An older build is allowed, as the way back. After a cut the same command goes on, with the backup of the first run. It refuses a reader without inkswitch, and one with another table: there it names restore and install. Options: (a) as written, recommended; (b) without the backup of its own, which is quicker by about a minute and a half and needs a change of principle III; (c) another name.

Answered 2026-12-29T10:20:27Z

> Yes, (a), as written. The maintainer, 2026-12-29.
<!-- SECTION:QUESTIONS:END -->
