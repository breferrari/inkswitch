---
id: ISW-114
title: Ask the reader's own parts which model it is
status: To Do
assignee: []
created_date: '2026-12-30T11:19:46Z'
labels:
  - phase-5
  - waits
milestone: 002-web-installer
dependencies: []
references:
  - docs/research/2026-12-30-x4c-and-x4-pro.md
  - specs/002-web-installer/spec.md
ordinal: 100000
workflow_history:
  - at: '2026-12-30T11:19:50Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for an X4 Pro and an X4C that can be read. A mark in a firmware says what the firmware was built for. This is about the reader itself, so that the owner need not be believed.

Two ways, by the note. First, the levels of pins 2, 9, 10, 14 and 18 in download mode: one read of a register, which changes nothing. Second, the motion sensor, which the X4C has and the X4 Pro was not seen to have: it is asked over two pins that both models use for the same bus. That writes registers of the chip and no flash. Only an answer says X4C. Silence says nothing.

If one of them holds, the page can choose the model by itself, or stop a wrong choice. The guard of the page lets neither write through today, so that change needs the maintainer's yes, like each run on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The levels of the pins are written down for both models, read more than once and with no key held
- [ ] #2 It is written down whether the sensor answers in download mode on an X4C, and is silent on an X4 Pro
- [ ] #3 The note says whether the page can tell the two models apart by itself
<!-- AC:END -->
