---
id: doc-2
title: 'Plan of tasks: 002-web-installer'
created_date: '2026-12-29T22:10:58Z'
labels:
  - plan-of-tasks
---
# Plan of tasks: 002-web-installer

What the tasks of the [web installer](../../specs/002-web-installer/spec.md) have in common. The maintainer said yes to the plan on 2026-12-29 with "i think it looks good for now, we adjust as we go once we have it", and to this list on the same day. A change to what was agreed goes back to the maintainer.

Before the phases: ISW-11 Read a reader's whole flash in a browser. ISW-82 Write to a reader's flash from a browser, on the emulated chip.

## Phase 1: Setup

**Purpose:** the data and an empty page that is put together the way the last one will be.

- ISW-84 Hold the readers and the known firmwares as data
- ISW-85 Put the page together from plain files

**Checkpoint:** the page opens in both browsers, held to its own files.

## Phase 2: Foundational

**Purpose:** one lead for the command line and the page. It has to be there before story 2, and does not hold up story 1.

- ISW-86 Write down each call that the commands make to esptool
- ISW-87 Let the shared rules lead install, add, update and restore

**Checkpoint:** the commands make the same calls as before.

## Phase 3: See the reader and save it (US1)

**Goal:** an owner sees what is on the reader and has a checked backup. Useful alone, and the smallest thing worth having.

**Independent test:** on an emulated reader, in Chromium and in Firefox, the table is right and the saved file equals the flash.

- ISW-88 Pick the reader, connect, and stop at a wrong one
- ISW-89 Show what is on the reader
- ISW-90 Save the backup from the page
- ISW-105 Look for what tells an X4C from an X4 Pro

**Checkpoint:** nothing in the page can write.

## Phase 4: Bring the reader back (US2)

**Goal:** a backup is put back from the page, also when the reader does not start any more.

**Independent test:** install with the command line, damage the loader, restore on the page, and compare the flash with the backup.

- ISW-91 Restore a backup from the page
- ISW-92 Try the read and the restore of the page on a reader

**Checkpoint:** the first write of the page to a real reader is a restore.

## Phase 5: Two firmwares (US3)

**Goal:** from any allowed start to two chosen firmwares, with one backup and one yes.

**Independent test:** on the emulated chip, each start and each choice ends in two firmwares that start, with cuts at each write.

- ISW-93 Set up both slots with one list of writes
- ISW-94 Add the command setup
- ISW-95 Take the firmware out of a full package
- ISW-96 Choose the firmwares and give their files
- ISW-97 Install from the page after one typed yes
- ISW-98 Go on after a cut from the page
- ISW-106 Try the update of the stock firmware under inkswitch

**Checkpoint:** the page and the command line leave the same flash.

## Phase 6: Update inkswitch (US4)

**Goal:** a newer loader and menu app, and nothing else changed.

**Independent test:** an older inkswitch on the emulated chip, updated from the page.

- ISW-99 Update inkswitch from the page

## Phase 7: To the public

**Purpose:** what has to be right before others use it. The page may go online with less than it will have: what was not tried on a reader is not in the public build.

- ISW-100 Decide about the older table of the maker
- ISW-101 Check the logos before the page is public
- ISW-102 Go through the page with the keyboard and a screen reader
- ISW-103 Put the page online
- ISW-104 Try the set-up of the page on a reader

## Order and what can go side by side

- ISW-84, ISW-85, ISW-86, ISW-95 and ISW-105 wait for nothing. ISW-82 is needed by ISW-88.
- Phase 2 can go beside phase 3. ISW-91 needs both.
- ISW-93 needs the lead and the data, not the page. ISW-94 comes after it, beside the page's own tasks.
- Phases 5 and 6 are built while ISW-92 waits for the maintainer. What was not tried on a reader stays in the build with `untried`.

## Strategy

Phases 1 and 3 first: a page that shows and saves. Then the restore, then the set-up. Each write to a real reader has its own yes and a fresh backup, and nothing goes online before the maintainer switches it on.
