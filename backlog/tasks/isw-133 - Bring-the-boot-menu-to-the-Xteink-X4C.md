---
id: ISW-133
title: Bring the boot menu to the Xteink X4C
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T16:31:41Z'
updated_date: '2026-12-31T17:08:54Z'
field_updated_at:
  status: '2026-12-31T16:32:01.091Z'
  assignee: '2026-12-31T16:32:01.091Z'
  content: '2026-12-31T17:08:54.076Z'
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
  - at: '2026-12-31T17:08:54Z'
    checked: {ac: [1, 2, 3, 6, 8, 9]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The X4C has the chip, the flash and the partition table of the X4 Pro, so the loader and the layout stay as they are. Its panel lines, its keys and the power of its card are wired differently, and it has no touch chip (freeink-sdk, docs/xteink-x4c-support.md). So it needs a profile and a menu app with its wiring. It is run in the emulator, on the machine x4c.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The menu draws on the emulated X4C with each of its three panels, and its picture is that of the X4 Pro
- [x] #2 Its side keys and Power move, select and wake as those of the X4 Pro do, and the keys below the screen move and select too
- [x] #3 A key that is stuck holds no other key back
- [ ] #4 A firmware starts from each slot, in the emulator, and so does a released one for this model
- [ ] #5 A set-up and a restore run on the emulated chip with esptool, with the menu app of this model
- [x] #6 A menu app that was built for another model is refused before anything is written
- [ ] #7 The checks of the X4 Pro give what they gave before
- [x] #8 No model is named outside profiles/ and test data (principle V), and a further model needs a folder there and no change to the rest
- [x] #9 The task says how the page and the command line come to the right menu app, and what they lack for this model
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. profiles/xteink-x4c: reader.toml, partitions.csv, pins.h, the panels and the touch file, as the X4 Pro has them. pins.h of both names the keys as a list, each with what it does.
2. One menu app for each model, and not one that knows both. The reader is a folder of profiles/ that the build takes: idf.py -C menu -B menu/build/xteink-x4c -DISW_READER=xteink-x4c app. Without it the X4 Pro's is built, in the folder of before.
   Why: the wiring is then a constant and nothing is guessed at the start. Size decides nothing: the X4 Pro's has 278,272 bytes, the X4C's 260,288, and the room is 516,096.
   Not taken: one app that asks the chips on the sensor bus which reader it is in. It has to drive pins before it knows (docs/research), and what does not answer says nothing. One app that reads the model from the record or the table: the reader of today has neither in it, a damaged record would leave the app without its pins, and the format would change. One app that looks for a mark in the slots: a wrong firmware in a slot would drive wrong pins.
3. The menu app says in a text for which model it was built. The installer's core refuses one that names another model, before anything is written. One without the text is taken as before.
4. keys.c goes by pins and not by what they do, so that one that is stuck does not hold back another with the same job.
5. The page takes the menu app of the model that was picked. web/build.mjs finds one for each model that works and compares the model in it.
6. The scripts in tests/emulator get --reader, with the X4 Pro as before without it. tests/emulator/x4c.h stays: the X4 Pro's own app is tried with an SSD1677 by it.
7. A set-up and a restore from the page on the emulated chip, and a released firmware for the X4C.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Parked for the release 0.1.0. The branch isw-133 has all of it.

Done: steps 1 to 6 of the plan, committed. The X4C has a profile and keeps its why_not in profiles/models.toml, so the page offers it to nobody and the command line does not know it.

How the right menu app is found: the page takes the one whose model is that of the reader that was picked. The command line takes what is in the build folder, and the core refuses one that names another model. What they lack: the command line cannot be told the model, so it takes an X4C for an X4 Pro, and an option for it changes its contract. The page's words for two models that work are not written (web/page/pick.js, web/page/keys.js, mixed_up_with of the X4C).

Checked:
- tests/emulator/keys.py: 62 of 62 on the X4C, 68 of 68 on the X4 Pro. The screens of the X4C are the stored pictures of the X4 Pro, byte for byte, with each of the three panels. With the keys.c of before, three of the four cases with a stuck key fail on the X4C.
- On the X4C: install.py 106 of 106, add.py 79 of 79. run.py 27 of 35: the eight others open the menu, and the script did not expect the line "menu: no touch chip answers". It is changed to, and was not run again.
- make -C common test, cargo fmt, clippy and tests with and without all features, the build for wasm32, ci-skips, built_test, emulator_test, guard and gate tests.
- web/build.mjs takes one menu app now, and two once the why_not is gone. It stops at a menu app for another model.

Not checked:
- The tests of web/ with a browser: 19 of 94 passed and 65 failed at once, and no cause was looked for. No browser had been named in BROWSER.
- On the X4C: update.py (stopped), remove.py, setup.py, back.py, put_back.py, and a released firmware.
- On the X4 Pro: every script of tests/emulator but keys.py. The cases of keys.py for the X4C are chosen by flash.HAS_TOUCH since its run, which leaves 61 and the shortest press.
- A set-up and a restore from the page on an X4C. The new steps of .github/workflows/ci.yml.

Next: rebuild the images of this commit, run the tests of web/ with a browser, then run.py --reader x4c and the scripts above. Then take the why_not out in a copy that is not committed, and run a set-up and a restore from the page on the machine x4c (chip() and page() in tests/browser take the reader's name), and start the released CrossPoint and CrossInk for the X4C from its slots.
A panel that gives no id is taken for an SSD1677 by ask.c, while freeink-sdk falls back to a UC8279 on the X4C.
<!-- SECTION:NOTES:END -->
