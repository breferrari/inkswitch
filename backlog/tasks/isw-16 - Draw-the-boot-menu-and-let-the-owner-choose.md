---
id: ISW-16
title: Draw the boot menu and let the owner choose
status: To Do
assignee: []
created_date: '2026-12-27T22:54:16Z'
updated_date: '2026-12-27T23:38:49Z'
field_updated_at:
  content: '2026-12-27T23:38:49.134Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: lists the slots by name and version, marks the chosen one, works with the buttons alone, starts the chosen one after a timeout, and has the setting Remember or Always ask. Writes the record and otadata, then restarts (FR-003 to FR-005).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, choosing the other firmware starts it, and it starts again at the next wake
- [ ] #2 The image fits its partition, checked in CI
- [ ] #3 On a reader, twenty switches leave both firmwares and the card as they were, written down
<!-- AC:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-27T23:38:49Z

> What does the boot menu show for a firmware that does not name itself? FR-003 wants a name and a version read from the image. Seen on 2026-12-28: CrossPoint 2.1.0 for several ESP32-S3 readers, CrossNext, Papyrix and some CrossInk images say 'arduino-lib-builder' there, and so do both slots of your reader, so the list would show two equal lines. (A) A small data file says how to find the name and the version of known firmwares elsewhere in their image, for example the text behind 'CrossPoint version: '. It keeps FR-003 also after a firmware updated itself, it is data and not logic (principle V), but it has to be kept up when a firmware changes. (B) The installer asks for a name when a firmware is added, and keeps it in the record. Simple, but after an update the version is the old one, so FR-003 and story 3 would have to change. (C) Both: A where it matches, else the name from B. Recommended: C.
<!-- SECTION:QUESTIONS:END -->
