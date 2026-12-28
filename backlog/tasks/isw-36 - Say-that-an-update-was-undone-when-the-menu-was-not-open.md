---
id: ISW-36
title: Say that an update was undone when the menu was not open
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T11:40:37Z'
updated_date: '2026-12-28T17:33:42Z'
field_updated_at:
  status: '2026-12-28T17:14:39.130Z'
  assignee: '2026-12-28T17:00:26.533Z'
  content: '2026-12-28T17:33:42.476Z'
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
  - at: '2026-12-28T17:14:39Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the review of ISW-31. An update that crashes at its first start restarts by itself. The loader undoes it and starts the firmware from before, and the owner sees no word of it, then or later. The same holds for a firmware that rejects its own update. Both leave a trace: an entry of otadata that does not count, with a higher sequence than the one that does. The trace stays until otadata is written again, so the menu has to remember that it said so, or it repeats itself at every opening.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When the menu opens next after such an update, it says so once
- [x] #2 The emulator has a case for it, and one where the menu opens again and does not repeat it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The trace is an entry of otadata with a right CRC, the state 'aborted' or 'invalid', and a higher sequence than the entry that counts. 'aborted' is written by the loader alone, after a trial that was not confirmed. 'invalid' is written by a firmware that goes back by its own call, also long after its update worked.

What was told is remembered in the record, in 'otadata seen'. The menu writes otadata only for a choice of the owner, as before. The sequence alone is not enough: esp_rewrite_ota_data() counts up from the entry that counts, so the next update after an undone one has the same sequence. But it brings another image into that slot, and the record has the hash of each slot's image. So 'told' is a sequence together with the image it was seen for.

1. common/, with tests on a computer: which entry was undone and not told, or none. It is told if its sequence is the one seen. All ones as the sequence seen means: not told.
2. When the menu finds an image in a slot that the record does not know, it sets the sequence seen of that slot's entry to all ones, in the same write that keeps the new hash. A cut after it loses nothing.
3. 'otadata seen' keeps the sequence of an entry only if that entry was undone and there is nothing left to tell about it. For every other entry it keeps all ones: one that counts, one on trial, one that is empty. Today every write keeps both sequences. Then an update that the owner tries once more from the menu would fail in silence, and so would a firmware that worked and goes back by itself later: its entry keeps its sequence.
4. isw_why.h: a new reason, ISW_WHY_UNDONE. It comes after everything that says why nothing starts and after an update that is on trial right now, and before a firmware that was overwritten, because that one repeats at each opening until ISW-17.
5. For 'aborted' the menu says 'An update was undone.', for 'invalid' 'The firmware went back by itself.' The second line of both is '<name> starts again.' After it is on the screen, the menu writes the record. A cut in that write leaves the older one, and the sentence comes once more.
6. Without a record of ours that may be written, the menu says nothing on the screen and one line in the log.
The installer follows rule 3 too, at every write of the record: an update that was undone before that write is no news. Its lists of writes stay, and the record's bytes change in this field.

What stays: the same file updated and undone twice with no opening of the menu in between is told once, and so is a second image if none of the two has a hash. An image that is written into the slot over the cable, beside an old undone entry, brings the sentence once more. An update that is on trial when the menu opens is told there, and once more after the loader undid it.

Tests on a computer: each state, a sequence that was seen, one that is lower, a wrong CRC, no entry that counts, all ones, and what each write of the record keeps. In keys.py: an update that is not confirmed, then two openings, of which only the first says it; another image that fails with the same sequence, which is told again; a trial that the owner starts once more and that fails again; a firmware that goes back by itself; an update over the other firmware that is undone, where the first opening says that it was undone and the second what was overwritten; and flashes as install and add leave them, with an old undone update, where the menu is silent. An entry as CrossPoint 2.1.0 writes it itself, 'new' and with a label of all ones. A picture of the new screen.

With it, from the reviews: a sentence at id_of() that its callers have checked the chip, and the revision of the fuse block in docs/proofs/what-counts-as-whole.md. The loader checks that one too (esp_image_format.c, line 801), and the note does not name it. Both released firmwares ask for 0 to 1.99.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The rules are in common/src/isw_undone.c, and the menu app writes otadata only for a choice, as before.
- A new image is known by its hash and not by any change of the record: the first opening after an install fills in the versions, and would have made an old undone update news.
- keys.py has nine cases for it. The test app got two orders: 'try', an update on trial whose state it writes itself, and 'back', esp_ota_mark_app_invalid_rollback_and_reboot(). The entries of CrossPoint 2.1.0 are the same bytes as those of flash.entry().
- docs/proofs/menu-in-the-emulator.md says which undone updates are not told, and which sentence may come once more.

- From the review of PR 37: the record forgets a told update as soon as the menu sees that its entry is not an undone one any more. So the same file that is tried again is told again, if the menu opened in between. While no entry counts, what was told stays told. keys.py has two cases more, eleven in all.
<!-- SECTION:NOTES:END -->
