---
id: ISW-5
title: Start a self-built loader with two apps in an emulator
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:53:50Z'
updated_date: '2026-12-27T23:33:09Z'
field_updated_at:
  status: '2026-12-27T23:33:09.082Z'
  assignee: '2026-12-27T23:24:33.374Z'
  content: '2026-12-27T23:33:09.082Z'
labels:
  - phase-1
milestone: 001-boot-menu
dependencies:
  - ISW-4
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 5000
workflow_history:
  - at: '2026-12-27T22:53:51Z'
    status: To Do
  - at: '2026-12-27T23:24:33Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:33:09Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P6. Build a full 16 MB image with the layout of plan.md, a loader that starts a fixed slot, and two different apps, and start it in an emulator that takes a full image. Write the result to docs/proofs/p6-emulator.md: which emulator, what it showed, what it cannot show.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both apps start, each from its slot, in the emulator
- [x] #2 A reset and a wake from sleep are told apart in the emulator, or the note says it cannot show that
- [x] #3 docs/proofs/p6-emulator.md says what was run and seen
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
No reader is used, and no image of one: this proof runs only on code of this repository.

**Emulator: eink-qemu 0.12.2,** the `x4pro` machine. By its documents it takes a full 16 MB image with its own bootloader and table, has the X4 Pro's buttons, and keeps apart a power-on, a software reset and a wake from deep sleep by timer or pin. Espressif's own QEMU does not get through deep sleep. It is run as a separate program, pinned by version and SHA-256, and nothing of it is copied into this repository. It runs without a network device and without elevated rights. The note has the release's address and the hash. What its documents say about sleep is a claim to test: the loader is not bent to make it show.

1. **Tools, outside the repository,** in `~/.local/share/inkswitch-tools/`: ESP-IDF v5.5.5 with the ESP32-S3 toolchain, and the emulator's release for this Mac. The emulator also needs glib, pixman, SDL2, libslirp, libgcrypt and libpng from Homebrew. Nothing is added to a shell profile or to PATH.
2. **The loader says why it started.** One line in its log: the reset reason of the chip, and whether that is a wake from deep sleep. It still starts the slot that otadata names, which is what ISW-7 needs. So "a fixed slot" is fixed by the otadata in the image, and the loader gets no switch that is only for this test.
3. **Two apps,** from one small project, `tests/emulator/app/`, built with two names. Each prints its name, the partition it runs from, the reset reason and the wake cause. Then it restarts itself once, sleeps on a timer once, and says that it is done. A count in RTC memory carries it through these steps.
4. **A script,** `tests/emulator/run`: puts loader, table, otadata, both apps and the menu app into a 16 MB image, runs the emulator without a window under a time limit, and compares the log with what is expected. Written first, and seen to fail.
   - otadata names slot 0: the first app starts, from app0.
   - otadata names slot 1: the second app starts, from app1.
   - otadata is empty: the menu app starts, from factory. This shows that otadata decides.
   - otadata names a slot whose image is missing or damaged: what ESP-IDF's own logic does then is written down, because the loader's later rules stand on it.
   - In each app's run the loader reports power-on, software reset and wake from deep sleep as three different things, in that order.
5. **The note,** `docs/proofs/p6-emulator.md`: what was run and seen, and what an emulator cannot show, such as the time a start takes on a reader, the USB connection, and the ROM's download mode by button. If a reset and a wake cannot be told apart, it says that.
6. The note says whether ESP-IDF's shortened path for a wake (CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP) is on. The loader stays under 32 KB: if it does not, the size is reported and the work stops, and no behaviour is trimmed to fit. CI still builds both projects. Running the emulator in CI is left to the tasks of phase 2, whose checkpoint asks for it. The script is written so that CI can use it.

A task is added for what comes after: CrossPoint from a private flash backup under this loader and the new table, in the emulator and on a computer only, as a rehearsal of ISW-7. That task says: no network device, the image stays outside every repository because it holds saved networks, and the maintainer's own yes before it runs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Six cases as expected in eink-qemu 0.12.2, on two runs, and four fail when the apps are swapped. The loader is 20,880 bytes. Evidence in docs/proofs/p6-emulator.md. A generated sdkconfig now lands in the build folder. ISW-26 is the rehearsal with a released firmware.
<!-- SECTION:NOTES:END -->
