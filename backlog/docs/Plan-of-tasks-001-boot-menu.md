---
id: doc-1
title: 'Plan of tasks: 001-boot-menu'
created_date: '2026-12-27T22:55:01Z'
labels:
  - plan-of-tasks
---
What the tasks of 001-boot-menu have in common. It names tasks by id and never says their state.

## Phase 1: Proofs and setup

**Goal**: every fact the design stands on is seen, in an emulator first and then on a reader, before something is built on it.
**Independent test**: each proof has a note in `docs/proofs/` or `docs/updates/` that says what was run and seen.
**Tasks**: ISW-4 Set up the projects and the checks. ISW-5 Loader and two apps in an emulator (P6). ISW-6 Full read and restore with a current esptool (P1). ISW-7 A released firmware under a self-built loader and the new table (P2). ISW-8 What each update path writes (P3). ISW-9 Resets and gestures (P5). ISW-10 Write back from the card (P4). ISW-11 A full read in a browser (P7).
**Checkpoint**: ISW-7 passed. If it failed, the plan goes back to the maintainer and nothing below is taken.

## Phase 2: The loader

**Goal**: a wake starts what was chosen, a reset starts the menu app, an update and a failed start are noticed (stories 1 and 4, part of 3).
**Independent test**: in the emulator, with two apps placed by hand.
**Tasks**: ISW-12 The record. ISW-13 Image headers and tables. ISW-14 Start what the record says. ISW-15 Notice an update and count failed starts.
**Checkpoint**: the loader is under 32 KB and the emulator runs pass in CI.

## Phase 3: The menu app

**Goal**: the boot menu lists, chooses and repairs (story 1 in full, story 3).
**Independent test**: in the emulator, then twenty switches on a reader.
**Tasks**: ISW-16 Draw the boot menu and choose. ISW-17 Say what an update displaced and write it back.
**Checkpoint**: after a real update of a hosted firmware on a reader, both start again.

## Phase 4: The installer

**Goal**: from one firmware to two and back, from a computer, with a checked backup before any write (stories 2 and 5).
**Independent test**: the tests against recorded answers run without hardware. On a reader: install, add, restore, compare.
**Tasks**: ISW-18 Check and refuse. ISW-19 Back up and verify. ISW-20 Install and add. ISW-21 Restore and remove.
**Checkpoint**: a backup taken after a restore equals the one taken before the install.

## Phase 5: The guide

**Tasks**: ISW-22 The guide from zero, and what each firmware's update does.
**Checkpoint**: SC-001.

## Dependencies

ISW-4 comes first. ISW-5 and ISW-6 can run side by side, and ISW-7 needs both. ISW-8, ISW-9 and ISW-10 need ISW-7 and can run side by side. ISW-12, ISW-13 and ISW-18 need only ISW-4 (ISW-18 also the file of ISW-6), so the shared code and the installer's checks can be built while the proofs run. ISW-14 needs ISW-9, ISW-12 and ISW-13. ISW-17 needs ISW-10, ISW-15 and ISW-16. ISW-20 needs ISW-16 and ISW-19.

## Parallel examples

- An agent on ISW-12, one on ISW-13 and one on ISW-18, while the maintainer's reader is used for ISW-6.
- ISW-8, ISW-9 and ISW-10 share one reader: one after the other, each with its own restore.

## Strategy

Emulator first, then the reader. A task that writes to a reader asks its owner before each write and ends with the reader restored, unless the next task needs the state. What only a reader can show is a criterion of its own, so that it holds up nothing that can be built without it. The web installer is the next feature: its "Shape" task is ISW-23, and it starts from ISW-11 and ISW-21.
