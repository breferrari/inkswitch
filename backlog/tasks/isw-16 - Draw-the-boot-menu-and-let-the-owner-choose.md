---
id: ISW-16
title: Draw the boot menu and let the owner choose
status: To verify
assignee: []
created_date: '2026-12-27T22:54:16Z'
updated_date: '2026-12-28T23:32:06Z'
field_updated_at:
  status: '2026-12-28T09:41:19.099Z'
  assignee: '2026-12-28T09:41:24.021Z'
  content: '2026-12-28T23:32:06.255Z'
labels:
  - phase-3
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-14
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 16000
workflow_history:
  - at: '2026-12-27T22:54:18Z'
    status: To Do
  - at: '2026-12-28T09:19:40Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T09:41:19Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 2, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: lists the slots by name and version, marks the chosen one, works with the buttons alone, and starts the chosen one after a timeout. Writes the record and otadata, then restarts (FR-003 to FR-005).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, choosing the other firmware starts it, and it starts again at the next wake
- [x] #2 The image fits its partition, checked in CI
- [ ] #3 On a reader, twenty switches leave both firmwares and the card as they were, written down
- [x] #4 A new image in a slot shows its own version, or the name alone, and never the version of the image before it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. common/, pure and tested on a computer:
   - isw_version: finds the version in an image. The rules are data, profiles/firmwares.txt, one line for each known firmware: the recorded name, and the text that stands before its version. A second kind of line names the library builders whose app description does not count. The menu app embeds the file. The order: the rule of the recorded name, else the app description unless it names a library builder, else nothing. The text is read in blocks, and a match across two blocks is found.
   - isw_menu: what a key does, and when the wait is over. State in, state out: the row, whether it still counts down, and what to do (nothing, draw, start slot N, sleep). Left and Right move, Power selects. Any key ends the countdown.
   - isw_mode_t goes away. The byte is written as 0 and read as 0 or 1.
2. menu/: main reads the record and the images, a screen file draws, a panel file drives. Portrait, as the maintainer saw it, without the setting's line. Each slot: name, version, and 'last used'. An empty slot says so and cannot be chosen. Two fonts, Spleen, with their notice.
3. The panel: the reader has one of three controllers (SSD1677, UC8179, UC8279). This task drives the UC8279 after freeink-sdk's driver (MIT), and asks the panel over its bus which one it is, as the SDK does. If it is another, the menu draws nothing, takes no keys, and starts the chosen slot after the wait. A new task brings the other two, and ISW-20 depends on it: nothing is installed on a reader whose screen the menu cannot draw. The emulator has the two UC controllers and not the SSD1677.
4. A choice: esp_ota_set_boot_partition(), which checks the image first, then the record, then a restart. The loader acts on otadata, so a cut between the two starts what was chosen. If otadata names the slot already, it is not written, and the same for the record. If the image is not good, nothing is written and the menu says so.
5. A changed hash in a slot: the menu reads the version, keeps the name as plan.md says, and writes the record once. Criterion 4.
6. No wait without an end: after a slot that did not start, or nothing to start, or a key and then no other, the menu says what is wrong and sleeps after 5 minutes. Power wakes it. That is a wake, so the loader tries the chosen slot, and the menu opens again if it does not start.
7. Tests in the emulator, run.py: keys by the monitor. Choose the other, both directions, and it starts again after a wake. No key: the chosen one after 30 s. A damaged choice. An empty slot. A changed image with a version, without one, and with a rule. The record and otadata are read back from the flash, and both slots compared. One picture of the screen is compared with a stored one.
8. tests/emulator/record.py makes the recording from release files that the caller gives, and stores none of them. The recording goes into the README. The proof note says what was seen with CrossPoint 2.1.0 and HA Paper 0.3.1, and whether they restart themselves in normal use.

Criterion 3 needs a reader: To verify at the end.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To Q1, another reading from the review of ISW-13: do not search images for text. An image is known by the SHA-256 it carries. The name and version shown are what the installer recorded when the firmware was added, and the app description is used only when it does not name a known library builder. That list would be data in profiles/. It is close to option B, with the same change to FR-003 and story 3 after an update.

From ISW-27: decision-6 answers Q1. The menu app looks for the version, only when the carried hash differs from the record's, and picks the rule by the recorded name. This task makes the data file in profiles/, with its format. plan.md says how a new image gets its name.

From the review of ISW-27, a suggestion: if the rule of an inherited name found a version before and finds none in the new image, the name is doubtful, and the menu can show that.

From ISW-14: the setting Remember or Always ask is gone, by the maintainer's word of 2026-12-28. Take isw_mode_t out of the code, and keep the byte of the record. The maintainer saw a draft of the screen, without the setting's line, and wants it as shown. If the chosen slot did not start, the menu app says so and waits.

From the review of ISW-14: when the chosen slot did not start, the menu app waits with the chip awake. Let it sleep after a while, or it empties the battery.

Changed from the plan: all three panel controllers are in, because the emulator has the SSD1677 on its X4 Classic, with the same chip and other pins. So no second task, and ISW-20 waits for none. From the reviews: after a key and then no other the slot used last starts, and the menu sleeps only when nothing can start. It waits for the keys to be up before a start, resets the panel after the question, and takes the voltage off it before it leaves.

Seen in the emulator only, docs/proofs/menu-in-the-emulator.md: 13 cases with keys, 12 of starts, and CrossPoint 2.1.0 and HA Paper 0.3.1 from the menu. Neither restarted itself when left alone.

The menu app has 21 KB left in its partition. If it gets too large, the second font goes first.

Which controller the maintainer's reader has is not known: its backup does not hold the vendor's setting. The menu app logs the answer.

To try on a reader, with ISW-7: criterion 3, twenty switches. Look also at the keys, the wake by Power from the menu app's sleep, a ghost of the menu in the firmware that starts, and what the panel answers.

At the first try on a reader, read the log line 'menu: panel' before believing the picture: silence is taken for an SSD1677.

From the review: held pins are released before the panel is asked, a refresh is waited for from its beginning, and two equal answers are needed. At the first try on a reader, watch the glass at a restart too: the SDK notes that a change of GPIO1 starts a refresh.

Seen on a reader on 2026-12-28, see docs/proofs/install-on-a-reader.md: the menu draws, the keys work, and one switch to the other firmware worked. Criterion 3, twenty switches, is still open. The log line 'menu: panel' was not read.

On 2026-12-29 two different firmwares, CrossPoint and CrossInk 2.1.0, were switched on the reader, seen in a video: from CrossInk to CrossPoint and back. Criterion 3 stays open: twenty switches. What two firmwares do to each other's files is ISW-55.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-27T23:38:49Z

> What does the boot menu show for a firmware that does not name itself? FR-003 wants a name and a version read from the image. Seen on 2026-12-28: CrossPoint 2.1.0 for several ESP32-S3 readers, CrossNext, Papyrix and some CrossInk images say 'arduino-lib-builder' there, and so do both slots of your reader, so the list would show two equal lines. (A) A small data file says how to find the name and the version of known firmwares elsewhere in their image, for example the text behind 'CrossPoint version: '. It keeps FR-003 also after a firmware updated itself, it is data and not logic (principle V), but it has to be kept up when a firmware changes. (B) The installer asks for a name when a firmware is added, and keeps it in the record. Simple, but after an update the version is the old one, so FR-003 and story 3 would have to change. (C) Both: A where it matches, else the name from B. Recommended: C.

Answered 2026-12-28T08:35:05Z by @breferrari

> A, chosen by the maintainer on 2026-12-28 from three options, after both reviewers picked it. The name is saved at install: the installer suggests one and the owner can change it. The version is read from the image, with a small data file that says where known firmwares keep it. If no version is found, only the name is shown. It is close to the question's option C, but the owner's name always wins.

Decision: decision-6 <!-- promotion: dff30593-28ca-4c9e-a4c2-a70aae4a190c -->
<!-- SECTION:QUESTIONS:END -->
