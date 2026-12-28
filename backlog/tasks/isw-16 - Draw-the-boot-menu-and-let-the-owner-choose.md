---
id: ISW-16
title: Draw the boot menu and let the owner choose
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:16Z'
updated_date: '2026-12-28T09:19:40Z'
field_updated_at:
  content: '2026-12-28T09:16:18.526Z'
  status: '2026-12-28T09:19:40.396Z'
  assignee: '2026-12-28T09:19:40.396Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: lists the slots by name and version, marks the chosen one, works with the buttons alone, and starts the chosen one after a timeout. Writes the record and otadata, then restarts (FR-003 to FR-005).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, choosing the other firmware starts it, and it starts again at the next wake
- [ ] #2 The image fits its partition, checked in CI
- [ ] #3 On a reader, twenty switches leave both firmwares and the card as they were, written down
- [ ] #4 A new image in a slot shows its own version, or the name alone, and never the version of the image before it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To Q1, another reading from the review of ISW-13: do not search images for text. An image is known by the SHA-256 it carries. The name and version shown are what the installer recorded when the firmware was added, and the app description is used only when it does not name a known library builder. That list would be data in profiles/. It is close to option B, with the same change to FR-003 and story 3 after an update.

From ISW-27: decision-6 answers Q1. The menu app looks for the version, only when the carried hash differs from the record's, and picks the rule by the recorded name. This task makes the data file in profiles/, with its format. plan.md says how a new image gets its name.

From the review of ISW-27, a suggestion: if the rule of an inherited name found a version before and finds none in the new image, the name is doubtful, and the menu can show that.

From ISW-14: the setting Remember or Always ask is gone, by the maintainer's word of 2026-12-28. Take isw_mode_t out of the code, and keep the byte of the record. The maintainer saw a draft of the screen, without the setting's line, and wants it as shown. If the chosen slot did not start, the menu app says so and waits.

From the review of ISW-14: when the chosen slot did not start, the menu app waits with the chip awake. Let it sleep after a while, or it empties the battery.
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
