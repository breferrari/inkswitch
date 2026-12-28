---
id: ISW-26
title: Rehearse the released firmware under our loader in the emulator
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T23:32:30Z'
updated_date: '2026-12-28T14:03:06Z'
field_updated_at:
  content: '2026-12-28T10:14:42.535Z'
  status: '2026-12-28T14:03:06.782Z'
  assignee: '2026-12-28T14:03:06.782Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies:
  - ISW-5
references:
  - specs/001-boot-menu/plan.md
ordinal: 25000
workflow_history:
  - at: '2026-12-27T23:32:32Z'
    status: To Do
  - at: '2026-12-28T14:03:06Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Before ISW-7 writes to a reader: start CrossPoint's public release for the X4 Pro under inkswitch's loader and the table of plan.md, in the emulator of docs/proofs/p6-emulator.md. The image is fetched from its release and checked against its SHA-256, never committed, and the emulator gets no network device. No private backup is used, so the state is a made one: empty nvs, and no history of updates. It does not replace ISW-7: an emulator shows how code behaves, not how a reader does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The release is fetched by its address and hash, and the run is skipped with a plain line when it cannot be
- [ ] #2 The released firmware starts, sleeps and wakes under our loader and the new table, or the note says what failed
- [ ] #3 A note in docs/proofs/ says what was seen, which release it was, and that it was not a reader's own state
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A first try on 2026-12-28, by hand, without a card: crosspoint-2.1.0-x4pro.bin, sha256 e815cb538285c64ec8c532bcb5b91fd327cfb2f83ae3174f2802fe005199b771, was loaded from both slots and began to run. In 75 seconds it said only that no card answered, restarted nothing and wrote nothing to the flash. Its screen, sleep and wake were not seen. An emulated card is the next step.

From the reviews of ISW-16: the menu app releases the pins that a firmware held for its sleep, the panel's power among them. Look at what the firmware finds when it starts after that.
<!-- SECTION:NOTES:END -->
