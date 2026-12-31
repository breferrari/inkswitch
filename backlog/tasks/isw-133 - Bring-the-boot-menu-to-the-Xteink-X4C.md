---
id: ISW-133
title: Bring the boot menu to the Xteink X4C
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T16:31:41Z'
updated_date: '2026-12-31T16:32:01Z'
field_updated_at:
  status: '2026-12-31T16:32:01.091Z'
  assignee: '2026-12-31T16:32:01.091Z'
  content: '2026-12-31T16:32:01.091Z'
labels:
  - phase-5
milestone: 002-web-installer
dependencies: []
references:
  - docs/research/2026-12-30-x4c-and-x4-pro.md
  - specs/001-boot-menu/spec.md
ordinal: 113000
workflow_history:
  - at: '2026-12-31T16:31:44Z'
    status: To Do
  - at: '2026-12-31T16:32:01Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The X4C has the chip, the flash and the partition table of the X4 Pro, so the loader and the layout stay as they are. Its panel lines, its keys and the power of its card are wired differently, and it has no touch chip (freeink-sdk, docs/xteink-x4c-support.md). So it needs a profile and a menu app with its wiring. It is run in the emulator, on the machine x4c.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The menu draws on the emulated X4C with each of its three panels, and its picture is that of the X4 Pro
- [ ] #2 Its side keys and Power move, select and wake as those of the X4 Pro do, and the keys below the screen move and select too
- [ ] #3 A key that is stuck holds no other key back
- [ ] #4 A firmware starts from each slot, in the emulator, and so does a released one for this model
- [ ] #5 A set-up and a restore run on the emulated chip with esptool, with the menu app of this model
- [ ] #6 A menu app that was built for another model is refused before anything is written
- [ ] #7 The checks of the X4 Pro give what they gave before
- [ ] #8 No model is named outside profiles/ and test data (principle V), and a further model needs a folder there and no change to the rest
- [ ] #9 The task says how the page and the command line come to the right menu app, and what they lack for this model
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. profiles/xteink-x4c: reader.toml, partitions.csv, pins.h, the panels and the touch file, as the X4 Pro has them. pins.h of both names the keys as a list, each with what it does.
2. One menu app for each model, and not one that knows both. The reader is a folder of profiles/ that the build takes: idf.py -C menu -B menu/build/x4c -DISW_READER=xteink-x4c app. Without it the X4 Pro's is built, in the folder of before.
   Why: the wiring is then a constant and nothing is guessed at the start. One app would be about as large, since the drivers of the panels are the same on both, and size decides nothing: each has about 280 KB of 504 KB.
   Not taken: one app that asks the chips on the sensor bus which reader it is in. It has to drive pins before it knows (docs/research), and what does not answer says nothing. One app that reads the model from the record or the table: the reader of today has neither in it, a damaged record would leave the app without its pins, and the format would change. One app that looks for a mark in the slots: a wrong firmware in a slot would drive wrong pins.
3. The menu app says in a text for which model it was built. The installer's core refuses one that names another model, before anything is written. One without the text is taken as before.
4. keys.c goes by pins and not by what they do, so that one that is stuck does not hold back another with the same job.
5. The page takes the menu app of the model that was picked. web/build.mjs finds one for each profile and compares the model in it.
6. The scripts in tests/emulator get --reader, with the X4 Pro as before without it. tests/emulator/x4c.h goes: the profile has its lines.
7. Pictures, a set-up and a restore on the emulated chip, a released firmware for the X4C.
<!-- SECTION:PLAN:END -->
