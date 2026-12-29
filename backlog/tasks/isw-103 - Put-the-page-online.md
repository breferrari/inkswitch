---
id: ISW-103
title: Put the page online
status: To Do
assignee: []
created_date: '2026-12-29T22:10:17Z'
updated_date: '2026-12-29T22:18:20Z'
field_updated_at:
  content: '2026-12-29T22:18:20.959Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies:
  - ISW-92
  - ISW-100
  - ISW-101
  - ISW-102
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 89000
workflow_history:
  - at: '2026-12-29T22:10:19Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub Pages at inkswitch.brennoferrari.com, by decision-25. A workflow builds the page from a commit on main. The maintainer switches Pages on and adds the DNS entry.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The workflow has no way to switch `untried` on (FR-009)
- [ ] #2 What the page does without the header against being embedded is decided and tested
- [ ] #3 The maintainer switched Pages on, and the page opens over https
- [ ] #4 The served files equal those of a build of the same commit
- [ ] #5 The README and the guide lead to the page
- [ ] #6 The address is verified for the maintainer's account and set in the repository before the DNS entry is made, by GitHub's documentation of that day. If Pages is switched off, the entry goes the same day
- [ ] #7 The file with the address, if there is one, is part of the build
- [ ] #8 What the README and the guide promise is what the page can do on that day, also when set-up is not yet in the public build
<!-- AC:END -->
