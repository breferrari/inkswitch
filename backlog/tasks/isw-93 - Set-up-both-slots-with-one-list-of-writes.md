---
id: ISW-93
title: Set up both slots with one list of writes
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:46Z'
updated_date: '2026-12-30T02:16:46Z'
field_updated_at:
  status: '2026-12-30T01:53:05.007Z'
  assignee: '2026-12-30T01:00:52.148Z'
  content: '2026-12-30T02:16:46.341Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-84
  - ISW-87
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 79000
workflow_history:
  - at: '2026-12-29T22:09:48Z'
    status: To Do
  - at: '2026-12-30T01:00:52Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T01:49:09Z'
    checked: {ac: [1]}
  - at: '2026-12-30T01:49:11Z'
    checked: {ac: [2]}
  - at: '2026-12-30T01:49:13Z'
    checked: {ac: [3]}
  - at: '2026-12-30T01:49:14Z'
    checked: {ac: [4]}
  - at: '2026-12-30T01:49:16Z'
    checked: {ac: [5]}
  - at: '2026-12-30T01:49:17Z'
    checked: {ac: [6]}
  - at: '2026-12-30T01:49:19Z'
    checked: {ac: [7]}
  - at: '2026-12-30T01:53:05Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core/src/setup.rs, by decision-20 and "The list for both slots" in plan.md. The choice is Choice for a slot in specs/002-web-installer/data-model.md. install and add become cases of the list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each pair of keep and new, with the first and with the second slot running before, gives a list after whose every write something whole starts, but for the loader and the table (FR-011, principle II)
- [x] #2 install and add write the same bytes as before
- [x] #3 A firmware that is too long, on trial, or an undone update is refused as an anchor
- [x] #4 A firmware in `not_seen_to_work` is not kept and not named to start (FR-021)
- [x] #5 nvs and littlefs stay as they are (FR-013)
- [x] #6 A script in tests/emulator starts the reader after each write and after a cut inside it
- [x] #7 The list says from which write on the reader depends on a firmware that never started on it, and that a kept older version is the anchor for a while, with settings that a newer one wrote
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One order of the writes in installer/core/src/setup/order.rs. install and add use it, and their bytes stay the same.
2. For each write: which firmware starts after a cut there, and what is known of it.
3. The refusals: an undone update, one on trial, one that is too long, one not seen to work, and a slot left empty beside a new firmware with nothing else to start.
4. A test in memory of every pair of choices, on every state of the slots and of otadata, with cuts in each write. The lists are written down in files.
5. tests/emulator/setup.py starts what each cut leaves.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence, on f782226 unless it says otherwise.

- AC1 and AC7: installer/core/tests/setup.rs, 864 combinations: as sold and with inkswitch, both slots whole, damaged or empty, six states of otadata, the four pairs, both slots to start. In each cut the firmware starts that the plan names for that write, with its word: Runs, Copied, Before, Unnamed or New. The lists are in setup_lists_sold.txt and setup_lists_there.txt.
- AC2: add_lists.txt and the tests of install are unchanged and pass. install.py 106 of 106, add.py 78 of 78, update.py 32 of 32, remove.py 132 of 132.
- AC3: on trial and undone are in setup.rs, too long is held by the test of install, which gives the same refusal.
- AC4: held by made images only. The version 7.6.8 of the stock firmware was not at hand. Its checksum is known from an earlier run in the emulator, and is in profiles/releases.toml.
- AC5: held in each of the 864 combinations.
- AC6: tests/emulator/setup.py, 510 of 510 starts in 27 set-ups. Started: the four pairs with the first and with the second slot running, as sold and with inkswitch, and those with one slot empty. Not started: damaged slots, an undone update, the same file for both slots, and cuts inside the loader and the table.

Where the plan left room:

- The second slot runs, the first is empty and kept, and the second gets a new firmware: the one that runs is copied into the first slot and stays there. The result has it as data, with the word Copied. ISW-94 and the page show it before the yes. It is to be seen by the maintainer, because the owner did not choose to fill that slot. The other way is to refuse the pair and to offer to put the new firmware into the empty slot.
- An empty slot beside a new firmware is refused only where the firmware that runs is the one to be replaced and the other slot is kept empty: such as the first slot whole, the second empty, and new and keep. The list in the test shows each.
- A set-up refuses to keep an update that was undone, and install keeps it as before. So one reader gets two answers. ISW-94 is not to close that gap by itself: whether install refuses it too, or a set-up can leave such a slot out of the menu, is the maintainer's.
- With inkswitch there, an undone update that the record has as told is not refused: the record cannot say whether the firmware in the slot is still that one.

chip.py on f782226: 138 of 138. With inkswitch there, an empty first slot that is kept beside a new second one is refused, and not filled with a copy: the plan has the copy only for a reader without inkswitch.

Proposed for plan.md, for the maintainer's yes. The code does both, and the plan does not say them yet:

- Step 1 of the list: the firmware that is copied into the empty first slot stays there, and the result shows it before the yes as a copy of the one that starts now. The other way is above.
- Under the record: if a firmware that was not seen to work runs in the first slot and goes, the record names the second one from its first write on. otadata still names the first until the table is there, so it is the anchor. Without this, two new firmwares on a reader with the stock version 7.6.8 would be refused.

A reader with the stock version 7.6.8 is refused to keep it. The refusal says to update it first, or to choose another firmware for that slot.

Where the checksum of 7.6.8 is from: the stock firmware for the X4 Pro that CrossPoint's web installer offered on 2026-12-29. The file is not kept here. Whoever has it can compare it with app_sha256 in profiles/releases.toml.

Run again on b119d27, which adds the list of writes after which our loader would start a firmware that was not seen to work there: setup.py 589 of 589 in 30 set-ups, install.py 106 of 106, add.py 78 of 78, remove.py 132 of 132, update.py 32 of 32, workspace 213 passed, all features 103 passed. chip.py ran on f782226, and not again.

The three new set-ups have a made image with the name and the version of 7.6.8 in the first slot, and two new firmwares. While it goes, the record names the second slot and otadata the first. The real loader and menu app start it then, as the plan says.
<!-- SECTION:NOTES:END -->
