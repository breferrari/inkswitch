---
id: ISW-96
title: Choose the firmwares and give their files
status: To Do
assignee: []
created_date: '2026-12-29T22:09:54Z'
updated_date: '2026-12-29T22:11:07Z'
field_updated_at:
  content: '2026-12-29T22:11:07.414Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-84
  - ISW-89
  - ISW-95
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 82000
workflow_history:
  - at: '2026-12-29T22:09:57Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and web/releases.js, with the object File in installer/web.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One or two new firmwares can be chosen, and nothing is chosen beforehand (FR-015)
- [ ] #2 The newest version is read from api.github.com alone. The others have a link to their project (FR-016)
- [ ] #3 Several files at once are told apart by the page, and each is compared with the project's checksum where there is one (FR-017)
- [ ] #4 A file for another model, one too long, and one that is no firmware are refused with the reason
- [ ] #5 The page works without an answer from GitHub
- [ ] #6 No firmware of a project is served by the page (FR-018)
<!-- AC:END -->
