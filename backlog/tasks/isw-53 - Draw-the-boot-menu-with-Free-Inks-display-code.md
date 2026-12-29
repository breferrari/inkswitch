---
id: ISW-53
title: Draw the boot menu with Free-Ink's display code
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:29:54Z'
updated_date: '2026-12-29T10:20:58Z'
field_updated_at:
  status: '2026-12-29T10:19:07.890Z'
  assignee: '2026-12-28T23:43:27.334Z'
  content: '2026-12-29T10:20:58.519Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - docs/research/2026-12-28-freeink-and-dessen.md
decisions:
  - decision-12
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
  - at: '2026-12-29T10:19:07Z'
    from: To verify
    status: Done
    checked: {ac: [4]}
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
- [x] #4 On a reader, the menu opens and starts both firmwares
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. freeink-sdk is linked in menu/freeink/sdk as a git submodule at one commit. The maintainer chose that over a copy of the files.
2. UcVcom.cpp, which writes to nvs, stays out. CI checks that the menu app has no nvs function.
3. panel.h keeps its shape. Our question to the panel stays, because the SDK does not ask on this reader.
4. The SDK waits for a UC panel without a limit. So it runs in a task of its own, and after 15 seconds the menu goes on as if it had no picture.
5. All scripts of the emulator that use the menu, two planted faults, and size, memory and time before and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Licence and notices of the pinned commit go where the others are. The size counts C++ and its runtime.

Size: 258,672 bytes of 516,096, C++ and its runtime included. Before: 218,368. Memory, measured in the emulator from before the panel to 'menu: ready': 110 KB of the heap on a UC8279, where the SDK keeps a second buffer for grey, and 62 KB on a UC8179. 209 KB stay free, 204 KB in the build with the card. This build has no PSRAM.
Pictures: keys.py compares them byte for byte with those of the code before. No difference on any of the three panels.
Time in the emulator, start to ready: 2.2 s on a UC8279, 2.3 to 2.4 on a UC8179, 2.6 on an SSD1677, up to 0.15 s more than the code before, in three runs of each. A key to its picture: 0.7 to 1.1 s, before 0.7 to 0.9.
Planted faults, each caught: no limit for the panel, and a panel that answers twice differently, which gives no picture and starts the slot used last.
When the panel hangs after a picture was there, the keys go on without one, as before. When it hangs at the first picture, no key is taken. After three crashes the menu then sleeps, and Power opens it again: it does not start the broken firmware.
Our port used the same voltage as the SDK without readings. If a panel would look better with its readings, that is not used, as before.
What the emulator cannot show: ghosts, contrast, real times, a pin that stays held, and the voltage.
To try, with the owner's yes. The menu app of commit 605c695 is the way back if nothing is drawn: there is no command yet that writes the menu app alone (ISW-57), so it is a restore of the backup and a new install with the installer of that commit. That puts the settings in nvs back to the day of the backup.
1. Install, press Reset, then Power. Read the line 'menu: panel' in the log: only that one of the three drivers is then seen on a reader.
2. Time from Power to the first picture, before it was 2 to 3 s.
3. Look for ghosts after several switches, and over the picture of each firmware.
4. Start both firmwares, and let each sleep and wake.

keys.py 42 of 42, run.py 22 of 22, released.py 3 of 3, back.py 862 starts with 404 cuts, none unexpected.

The check for principle V reads our C++ now, which it did not. It looks at our own files, and a linked repository is none of them, so it needs no exception.
The tests ran with a copy of 24 files. They are the same, byte for byte, as those of the linked commit, and keys.py ran again on a build from the link.
tools/clean-up can remove a worktree with a linked repository: git refuses that without --force, so the tool looks into it first, for changes, commits and stashes that are nowhere else.
The menu's picture over CrossPoint's page and over its sleep picture is the same as over an empty panel, in the emulator: released.py checks it.
The SDK's wait for a UC panel sleeps a tick in each round, so a panel that hangs does not take the processor.
On the last code: keys.py 44 of 44, run.py 22 of 22, released.py 3 of 3. back.py had one case of 404 that did not end. The menu app of main has the same stop, in 1 of 141 repeats of that case: the run stopped, the emulator's clock stood, and asking for the clock let it go on. It is looked at apart from this task.
The first head of the pull request was red: 'make -C common test' was not run before the push, and would have shown it.
Not checked: the pins and SPI that a firmware finds, beyond that CrossPoint starts, sleeps and wakes.

On the maintainer's reader, 2026-12-29: the menu opens and both firmwares run. In docs/proofs/two-firmwares-on-a-reader.md. The line 'menu: panel' was not read.

CrossInk was started by a tap. CrossPoint ran after it, which only the menu can bring about: a wake and a restart keep the firmware that ran last.
<!-- SECTION:NOTES:END -->
