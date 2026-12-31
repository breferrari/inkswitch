---
id: ISW-124
title: Fetch a chosen firmware through a relay
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:37:01Z'
updated_date: '2026-12-31T15:44:21Z'
field_updated_at:
  content: '2026-12-31T13:29:18.155Z'
  status: '2026-12-31T15:44:21.549Z'
  assignee: '2026-12-31T15:44:21.549Z'
labels: []
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
documentation:
  - doc-2
decisions:
  - decision-29
ordinal: 108000
workflow_history:
  - at: '2026-12-31T11:37:03Z'
    status: To Do
  - at: '2026-12-31T11:56:19Z'
    checked: {ac: [1]}
  - at: '2026-12-31T15:44:21Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer asked for it on 2026-12-31: to download each file and give it to the page is tedious. GitHub lets a page read the list of releases, and not the files. A relay of inkswitch's own passes a file on. The page compares it with the checksum in GitHub's own list, so the relay is not trusted. Without the relay the page works as now. The words for the spec are in the plan below, as proposed. Nothing goes online before the maintainer's own yes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer approved the words for the spec
- [ ] #2 One click fetches a chosen release, and a file with another checksum than that of GitHub's list is refused
- [ ] #3 The relay passes on only release files of the projects that are listed, and stores nothing
- [ ] #4 Without an answer of the relay the page offers the download by hand
- [ ] #5 The licence of each listed project was read, and allows that its file is passed on
- [ ] #6 The terms and limits of the host were read, and allow this use
- [ ] #7 The maintainer put the relay online
- [ ] #8 A fetched file that is another one, or that cannot go into its slot, ends the work before any write
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
FR-016, FR-018, FR-022 and FR-031 have the rule. Read the terms of the host's developer platform first: its general terms restrict large files on the plain delivery network and name that platform as the way for them. Switch its logs off, which are on for a new one. Read on 2026-12-31: CrossPoint's LICENSE puts its own code under MIT, and says that the combined firmware is under GPLv3, so the page links its source. CrossInk's repository says MIT. Whether its firmware is under GPLv3 too is to be read. Both lists give a SHA-256 for each file seen for the X4 Pro.
<!-- SECTION:PLAN:END -->
