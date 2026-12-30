---
id: ISW-114
title: Ask the reader's own parts which model it is
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-30T11:19:46Z'
updated_date: '2026-12-30T11:26:52Z'
field_updated_at:
  status: '2026-12-30T11:23:35.160Z'
  assignee: '2026-12-30T11:23:35.160Z'
  labels: '2026-12-30T11:23:35.160Z'
  content: '2026-12-30T11:26:52.527Z'
labels:
  - phase-5
milestone: 002-web-installer
dependencies: []
references:
  - docs/research/2026-12-30-x4c-and-x4-pro.md
  - specs/002-web-installer/spec.md
ordinal: 100000
workflow_history:
  - at: '2026-12-30T11:19:50Z'
    status: To Do
  - at: '2026-12-30T11:23:35Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A mark in a firmware says what the firmware was built for. This is about the reader itself, so that the owner need not be believed. The X4C has a motion sensor and the X4 Pro a touch chip, on the same bus, by Free-Ink's SDK. tests/chip/which_model.py asks for both. The levels of the pins that are keys on the X4C are a second way.

Open for the page: before the first answer the script drives two pins, and on a reader that is neither model nobody knows what they do. So it is no way yet to find the model of an unknown reader. The guard of the page lets no such write through today. Both need the maintainer's yes, like each run on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The levels of the pins are written down for both models, read more than once and with no key held
- [ ] #2 It is written down whether the sensor answers in download mode on an X4C, and is silent on an X4 Pro
- [ ] #3 The note says whether the page can tell the two models apart by itself
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
tests/chip/which_model.py asks for a part that only one of the two models has. In the emulator it knows the X4C by its motion sensor and the X4 Pro by its touch chip, and stops at a third reader. The Xteink X4 has another chip. Next: a run on an X4 Pro, with the yes of its owner. It writes no flash.
<!-- SECTION:NOTES:END -->
