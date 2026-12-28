---
id: ISW-26
title: Rehearse the released firmware under our loader in the emulator
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T23:32:30Z'
updated_date: '2026-12-28T14:25:23Z'
field_updated_at:
  status: '2026-12-28T14:25:23.341Z'
  assignee: '2026-12-28T14:03:06.782Z'
  content: '2026-12-28T14:25:23.341Z'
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
  - at: '2026-12-28T14:25:23Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Before ISW-7 writes to a reader: start CrossPoint's public release for the X4 Pro under inkswitch's loader and the table of plan.md, in the emulator of docs/proofs/p6-emulator.md. The image is fetched from its release and checked against its SHA-256, never committed, and the emulator gets no network device. No private backup is used, so the state is a made one: empty nvs, and no history of updates. It does not replace ISW-7: an emulator shows how code behaves, not how a reader does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The released firmware starts, sleeps and wakes under our loader and the new table, or the note says what failed
- [x] #2 A note in docs/proofs/ says what was seen, which release it was, and that it was not a reader's own state
- [x] #3 The script starts only the pinned release, says where to get it, and says 'not run' without it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
A first look showed: released CrossPoint 2.1.0 starts from the menu under our loader, sleeps when Power is pressed, and wakes with 'reset reason 5, wake' and no menu. Without a card it only shows 'SD card error', so a real rehearsal needs one.

1. tests/emulator/released.py --qemu <file> [--firmware <file>] [--card-maker <mksd.py>]. It fetches the release by its address, or takes a file, and goes on only if the SHA-256 is the pinned one. If it cannot be had, it says so in one line and ends with 0. A file with another hash is a failure and is never started. The download goes to the user's cache folder, never into the repository. The emulator gets no network device.
2. The card holds one plain text book that the script writes itself, with a number on each line, so a picture says which page is open.
3. The course: power-on, the menu, CrossPoint, open the book, turn some pages, sleep with Power, wake with Power. Wanted: no menu, the loader says 'wake', and the picture is the same page as before the sleep. Then Reset: wanted is the menu, with CrossPoint marked. Then the same sleep once more, to see that the loader's count of crashes stays out of it.
4. Afterwards both slots, the loader, the table and the menu app have to be unchanged. What CrossPoint wrote to nvs, otadata and littlefs is listed in the note.
5. docs/proofs/released-firmware-in-the-emulator.md: what was seen, which release, and that it is a made state and not a reader's. It also says what an emulator cannot show.
6. docs/proofs/add-in-the-emulator.md says that CrossPoint 'started, and went to sleep'. It had no card, and showed an error before that. Corrected here.

No new CI job: it needs the emulator and a third party's download.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A first try on 2026-12-28, by hand, without a card: crosspoint-2.1.0-x4pro.bin, sha256 e815cb538285c64ec8c532bcb5b91fd327cfb2f83ae3174f2802fe005199b771, was loaded from both slots and began to run. In 75 seconds it said only that no card answered, restarted nothing and wrote nothing to the flash. Its screen, sleep and wake were not seen. An emulated card is the next step.

From the reviews of ISW-16: the menu app releases the pins that a firmware held for its sleep, the panel's power among them. Look at what the firmware finds when it starts after that.

Changed from the plan and from the first criterion: the script takes a file and downloads nothing. mind's review: a test that reaches the network fails for reasons that are not ours, and a script in a public repository should not fetch and run a third party's binary. The card is written by the script too, tests/emulator/card.py, since eink-qemu's own tool needs programs that a Mac does not have.

Evidence, 2026-12-28: released.py 3 of 3, in under three minutes. It fails with a loader that opens the menu at a wake. docs/proofs/released-firmware-in-the-emulator.md.
<!-- SECTION:NOTES:END -->
