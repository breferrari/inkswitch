---
id: ISW-53
title: Draw the boot menu with Free-Ink's display code
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:29:54Z'
updated_date: '2026-12-28T23:59:39Z'
field_updated_at:
  status: '2026-12-28T23:57:43.070Z'
  assignee: '2026-12-28T23:43:27.334Z'
  content: '2026-12-28T23:59:39.709Z'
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
  - at: '2026-12-28T23:56:07Z'
    checked: {ac: [1, 2, 3]}
  - at: '2026-12-28T23:57:43Z'
    from: In Progress
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The menu's panel code is a port of parts of freeink-sdk, made by hand. Use the SDK's display code instead, pinned to one commit, with its licence notice, so that its panel drivers are kept up by others. Its driver for the UC panels keeps a voltage in NVS, which belongs to the hosted firmwares: the menu leaves that out. Keys and card stay ours. The loader does not change. Facts: docs/research/2026-12-28-freeink-and-dessen.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The menu app fits its partition, and the task names its size
- [x] #2 In the emulator keys.py passes, and the pictures are those of the menu before, or each difference is named
- [x] #3 A test shows that the menu writes nothing to nvs
- [ ] #4 On a reader, the menu opens and starts both firmwares
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The files of freeink-sdk that the menu needs go into menu/freeink/sdk as a copy, each unchanged, with a list of sums that CI checks. Not a submodule: a build of today has to be possible when the other repository is gone.
2. UcVcom.cpp, which writes to nvs, stays out. CI checks that the menu app has no nvs function.
3. panel.h keeps its shape. Our question to the panel stays, because the SDK does not ask on this reader.
4. The SDK waits for a UC panel without a limit. So it runs in a task of its own, and after 15 seconds the menu goes on as if it had no picture.
5. All scripts of the emulator that use the menu, two planted faults, and size, memory and time before and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Licence and notices of the pinned commit go where the others are. The size counts C++ and its runtime.

Size: 258,704 bytes of 516,096, C++ and its runtime included. Before: 218,368. Memory: 2.5 KB more at rest. From reading, not measured: 56 KB of the heap for one frame and the stack of the task.
Pictures: keys.py compares them byte for byte with those of the code before. No difference on any of the three panels.
Time in the emulator, start to ready: 2.2 s on a UC8279, 2.3 to 2.4 on a UC8179, 2.6 on an SSD1677, up to 0.15 s more than the code before, in three runs of each. A key to its picture: 0.7 to 1.1 s, before 0.7 to 0.9.
Planted faults, each caught: no limit for the panel, and a panel that answers twice differently, which gives no picture and starts the slot used last.
New: when the panel hangs after a key, the menu takes no more keys and starts the slot used last. The code before went on taking keys that nobody could see.
Our port used the same voltage as the SDK without readings. If a panel would look better with its readings, that is not used, as before.
What the emulator cannot show: ghosts, contrast, real times, a pin that stays held, and the voltage.
To try, with the owner's yes. The menu app of commit 605c695 is the way back if nothing is drawn: write it again with the installer of that commit, after a restore.
1. Install, press Reset, then Power. Read the line 'menu: panel' in the log: only that one of the three drivers is then seen on a reader.
2. Time from Power to the first picture, before it was 2 to 3 s.
3. Look for ghosts after several switches, and over the picture of each firmware.
4. Start both firmwares, and let each sleep and wake.

keys.py 42 of 42, run.py 22 of 22, released.py 3 of 3, back.py 862 starts with 404 cuts, none unexpected.

The copy names readers, so the check for principle V leaves menu/freeink/sdk out. It reads our C++ now, which it did not. Whether the principle allows the copy is for the maintainer to say before the merge.
Not checked: the menu's picture over one that a firmware left, and the pins and SPI that a firmware finds, beyond that CrossPoint starts, sleeps and wakes.
<!-- SECTION:NOTES:END -->
