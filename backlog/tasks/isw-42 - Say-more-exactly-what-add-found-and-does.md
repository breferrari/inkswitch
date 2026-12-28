---
id: ISW-42
title: Say more exactly what add found and does
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T14:03:07Z'
updated_date: '2026-12-28T15:35:53Z'
field_updated_at:
  status: '2026-12-28T15:35:53.988Z'
  assignee: '2026-12-28T15:24:10.516Z'
  content: '2026-12-28T15:35:53.988Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-35
ordinal: 38000
workflow_history:
  - at: '2026-12-28T14:03:09Z'
    status: To Do
  - at: '2026-12-28T15:24:10Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T15:35:53Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the reviews of PR 31. None of it is a fault in what is written, only in what the owner reads.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chip revision that cannot be read is not called another revision
- [x] #2 If an addition was cut after its image was whole, and another image is given, the question says that a whole firmware goes that no backup has
- [x] #3 With nothing named in otadata, the question says that the boot menu opened at each start, and that the firmware that stays is chosen from now on
- [x] #4 After a cut in the last write, it says that the menu may show other names than the given ones until it is run again
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Only what the owner reads changes. The list of writes stays the same, byte for byte, and a test holds that.

1. AddRefusal::UnknownRevision, for a chip revision that is no number: 'the revision of this reader's chip cannot be read'. It is refused as before, also for an image that names no revision.
2. Addition.unchosen compares the slot that stays with the one that starts now, and not with what otadata names. With nothing named, ESP-IDF starts the first slot that it can: if that is the one that stays, the question says 'It is still the one that starts'. The write to otadata stays, since it is what makes that sure.
3. Job::begin already has what is on the reader. It gives that back with the write to begin with. A function of the core, add::unsaved, looks at the slot in it: an image that a loader would start, and that is neither the backup's nor the given file's. The question then says: 'The run before put "X" there. It goes too, and no backup has it.' If the image carries no hash, nobody can tell whether it is whole, and the sentence holds for that too.
4. Stopped says whether it was the last write. If so, go_on says that until the command ran again, the menu may show both firmwares by the names that they have themselves.

Tests first, in the core and with the stand-in: each sentence where it belongs, and not where it does not. For 3 also: the same file again, a cut in the middle of the image, and a slot that is as the backup has it. For 4 also: a cut in the first write of the record, with --slot. Planted faults for each. chip.py --only add.

With it, from the reviews of PR 33: the unit test for a backup without a folder in its name no longer makes a folder in the checkout.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Two criteria were changed while building, because the first wording was not true:
- With nothing named in otadata our loader starts no firmware by itself. The boot menu opens at each start, also after a sleep (common/src/isw_start.c). So what starts does change, and the question says so. Found in inkslate's review of the plan.
- After a cut in the last write the menu gives the new firmware the name of the one that ran before, as for an update. So the names it shows are 'other names', and not always the firmware's own.

Evidence, 2026-12-28: core/tests/add.rs and cli/tests/add.rs. Eleven planted faults, all caught. The lists of writes for 42 flashes and slots are the same as before this change, byte for byte.
<!-- SECTION:NOTES:END -->
