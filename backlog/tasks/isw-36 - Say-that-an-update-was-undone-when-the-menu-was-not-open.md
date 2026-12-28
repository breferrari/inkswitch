---
id: ISW-36
title: Say that an update was undone when the menu was not open
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T11:40:37Z'
updated_date: '2026-12-28T17:01:13Z'
field_updated_at:
  status: '2026-12-28T17:00:26.533Z'
  assignee: '2026-12-28T17:00:26.533Z'
  content: '2026-12-28T17:01:13.659Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 33000
workflow_history:
  - at: '2026-12-28T11:40:39Z'
    status: To Do
  - at: '2026-12-28T17:00:26Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the review of ISW-31. An update that crashes at its first start restarts by itself. The loader undoes it and starts the firmware from before, and the owner sees no word of it, then or later. The same holds for a firmware that rejects its own update. Both leave a trace: an entry of otadata that does not count, with a higher sequence than the one that does. The trace stays until otadata is written again, so the menu has to remember that it said so, or it repeats itself at every opening.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the menu opens next after such an update, it says so once
- [ ] #2 The emulator has a case for it, and one where the menu opens again and does not repeat it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The trace is an entry of otadata with a right CRC, the state 'aborted' or 'invalid', and a higher sequence than the entry that counts. The record has 'otadata seen', the two sequence numbers at its last write. The menu app and the installer write that field, and nothing reads it. So the record can remember what was said, and its format stays.

1. common/: a function of its own, tested on a computer. It gets both entries and 'otadata seen', and gives the entry of an update that was undone and that the owner was not told of, or none. An entry whose sequence is the one seen was told.
2. isw_why.h: a new reason, ISW_WHY_UNDONE. It comes after everything that says why nothing starts and after an update that is on trial right now, and before a firmware that was overwritten, because that one repeats at each opening until ISW-17.
3. The menu says: 'An update was undone.' and 'It did not say that it works.' After it is on the screen, the menu writes the record, and so it is said once. After a cut in between it is said again. This is one write for each undone update, by the menu app and not by the loader (FR-016).
4. An update on trial, when the menu opens in the middle of it, is told today as 'An update did not say it works'. The loader undoes it at the next start. The owner has heard it then, so the record remembers that one too. If the owner starts the update once more from the menu, the record forgets it, so a second failure is told again.
5. If there is no record of ours that may be written, the menu says nothing about an undone update, as today. It could not remember it, and would say it at each opening.

Tests: the function with each state, a sequence that was seen, one that is lower, a wrong CRC, and no entry that counts. In keys.py: an update that is not confirmed, then two openings, of which only the first says it; a firmware that rejects its update; and an update on trial that is tried once more and fails again. A picture of the new screen.
<!-- SECTION:PLAN:END -->
