---
id: ISW-97
title: Install from the page after one typed yes
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:58Z'
updated_date: '2026-12-30T20:00:01Z'
field_updated_at:
  content: '2026-12-30T16:02:45.768Z'
  status: '2026-12-30T20:00:01.785Z'
  assignee: '2026-12-30T20:00:01.785Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-91
  - ISW-93
  - ISW-96
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 83000
workflow_history:
  - at: '2026-12-29T22:10:01Z'
    status: To Do
  - at: '2026-12-30T20:00:01Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and the objects Plan and Work in installer/web for set-up. Behind `untried`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list shows the flash as it will be, what changes, goes and stays, and names the files of the backup (FR-008)
- [ ] #2 It says what was seen in an emulator only, never seen, or is newer than what was seen (FR-020)
- [ ] #3 Nothing is written before the typed yes, and that yes covers the whole list
- [ ] #4 Each write is compared with the chip's checksum (FR-010)
- [ ] #5 The page and `inkswitch setup` leave the same flash (SC-003)
- [ ] #6 It passes in Chromium and in Firefox, for each starting point of the draft
- [ ] #7 Before the yes the page says what is known of the settings that the chosen two share, or that it is not known (FR-013)
- [ ] #8 What the rules say of the anchor stands in the list before the yes
- [ ] #9 Two versions of one firmware get two names, because the set-up refuses the same name twice, and the owner does not meet that refusal
- [ ] #10 A previous version that nobody saw under inkswitch is said to be that before the yes (FR-020), and also that an older version may not read what a newer one saved, unless a try showed that it does
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The starting points: a reader with the stock firmware alone, one with another firmware alone, and one with inkswitch and two firmwares. Each also with the second slot running.

From ISW-96: what the list says before the yes of a firmware's own update, and of where it was seen (FR-020), goes by the file: by its checksum, or by what it calls itself. It does not go by the name of the choice that the file was given for. Where the file cannot tell, the list says that it is not known.

Two versions of one firmware that the owner puts into both slots are there to stay: both slots get the mark of ISW-112, and each refuses its own update then.

CrossPoint's nightly has only a link: no list that the page may read has its checksum. The page cannot say whose file it is, so it comes in as one the owner vouches for. What FR-020 says before the yes matters most there.
<!-- SECTION:NOTES:END -->
