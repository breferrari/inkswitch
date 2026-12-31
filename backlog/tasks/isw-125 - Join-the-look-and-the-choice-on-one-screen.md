---
id: ISW-125
title: Join the look and the choice on one screen
status: To Do
assignee: []
created_date: '2026-12-31T11:56:20Z'
updated_date: '2026-12-31T13:01:25Z'
field_updated_at:
  content: '2026-12-31T13:01:25.564Z'
labels:
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 109000
workflow_history:
  - at: '2026-12-31T11:56:22Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page. The page shows what is on the reader and asks for the new firmwares on the same screen, before a backup. The question on the model gets the title Connect your reader. The look of the page stays as it is: only steps and text go. Asked for by the maintainer on 2026-12-31 after a run on their reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From the connected reader to the choice there is one screen
- [ ] #2 No screen has another layout than before, and the brand and model screen is unchanged
- [ ] #3 The drawn reader shows the firmwares that the reader will have
- [ ] #4 The brand and logo at the top lead to the first screen. While the reader is copied or written they do nothing
- [ ] #5 A quiet link beside Cancel leads to the restore of a backup
- [ ] #6 A version that was not tried with inkswitch says so in one line under the version, and one that was says nothing
- [ ] #7 A locked reader, a firmware for another model and a later inkswitch take the place of the screen with what is on the reader, in the same layout: a title with what was found, one sentence, one button. A damaged firmware says so in its box, with Replace beside it
- [ ] #8 If the list of versions or a firmware cannot be had, the page says so where it would be, says that nothing was written, and offers the way on
- [ ] #9 A late answer when the stub starts is tried again, and no message of the library stands alone before the owner
- [ ] #10 The footer is the one of the coming-soon page, with the copyright line. Version, commit, checksums and licences are folded under About this version, and nothing of today's footer is lost
- [ ] #11 The texts are the ones the maintainer settled in the draft of 2026-12-31: plain words, no text twice on a screen, and Why not the others stays
<!-- AC:END -->
