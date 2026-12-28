---
id: ISW-36
title: Say that an update was undone when the menu was not open
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T11:40:37Z'
updated_date: '2026-12-28T17:02:48Z'
field_updated_at:
  status: '2026-12-28T17:00:26.533Z'
  assignee: '2026-12-28T17:00:26.533Z'
  content: '2026-12-28T17:02:48.800Z'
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
The trace is an entry of otadata with a right CRC, the state 'aborted' or 'invalid', and a higher sequence than the entry that counts.

What was told cannot be remembered by the sequence alone: esp_rewrite_ota_data() counts up from the entry that counts, so the next update after an undone one has the same sequence. An owner who tries a failing update again would hear nothing of the second failure. So the menu remembers it in the entry itself. 'aborted' is what the loader writes when it undoes an update, and 'invalid' what a firmware writes that rejects its own. ESP-IDF treats both alike: neither counts, and esp_ota_get_last_invalid_partition() finds either.

1. common/: a function of its own, tested on a computer. It gets both entries and 'otadata seen' of the record, and gives the entry of an update that was undone and that the owner was not told of, or none. 'aborted' was not told. 'invalid' was told if its sequence is the one seen. If the one seen is 0, the entry was undone before inkswitch wrote its record: that is no news, and the menu takes it as told without a word.
2. isw_why.h: a new reason, ISW_WHY_UNDONE. It comes after everything that says why nothing starts and after an update that is on trial right now, and before a firmware that was overwritten, because that one repeats at each opening until ISW-17.
3. For 'aborted' the menu says: 'An update was undone.' For 'invalid' it says: 'The firmware went back by itself.', because a firmware may also call esp_ota_mark_app_invalid_rollback() long after its update worked. The second line of both is '<name> starts again.' After it is on the screen, the menu writes the record if the sequence is not the one seen, and then 'invalid' into an entry that is 'aborted'. The record comes first: after a cut in between the entry is still 'aborted', and the same sentence comes once more. This is the sector of the entry that does not count: the other one, by which the loader starts, is not touched. A cut after the erase loses only the trace. A cut before it says the message again. The loader writes nothing for it (FR-016).
4. Without a record that may be written, an 'aborted' entry is told once all the same. An 'invalid' one is not told, because the menu would repeat it.
5. The installer writes 0 into 'otadata seen' for an entry that is undone at that time, at every write of the record. ESP-IDF counts from 1, so 0 is no sequence. All ones still say that the entry was empty: an update that comes after it is news. So no command is followed by the message.

What stays: a firmware that rejects its own update a second time with the same sequence is told once. An update that was still on trial when the menu opened is told there, as today, and once more after the loader undid it.

Tests: the function with each state, a sequence that was seen, one that is lower, a wrong CRC, no entry that counts, and 0 and all ones as the sequence seen. In keys.py: an update that is not confirmed, then two openings, of which only the first says it; the same update tried again, which is told again; a firmware that goes back by itself; and an update that was written over the other firmware and then undone, where the first opening says that it was undone and the second what was overwritten. The entry that counts has to be the same bytes before and after. A flash as install and add leave it, with an old undone update in it, where the menu must stay silent. A picture of the new screen.
<!-- SECTION:PLAN:END -->
