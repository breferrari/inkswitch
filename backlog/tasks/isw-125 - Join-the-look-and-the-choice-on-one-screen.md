---
id: ISW-125
title: Join the look and the choice on one screen
status: To Do
assignee: []
created_date: '2026-12-31T11:56:20Z'
updated_date: '2026-12-31T13:29:23Z'
field_updated_at:
  content: '2026-12-31T13:29:23.431Z'
labels:
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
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
- [ ] #2 The drawn reader shows the firmwares that the reader will have
- [ ] #3 The brand and logo at the top lead to the first screen. While the reader is copied or written they do nothing
- [ ] #4 A quiet link beside Cancel leads to the restore of a backup
- [ ] #5 A version that was not tried with inkswitch says so in one line under the version, and one that was says nothing
- [ ] #6 A locked reader, a firmware for another model and a later inkswitch take the place of the screen with what is on the reader, in the same layout: a title with what was found, one sentence, one button. A damaged firmware says so in its box, with Replace beside it
- [ ] #7 If the list of versions or a firmware cannot be had, the page says so where it would be, says that nothing was written, and offers the way on
- [ ] #8 The footer is the one of the coming-soon page, with the copyright line. Version, commit, checksums and licences are folded under About this version, and nothing of today's footer is lost
- [ ] #9 No screen has another layout than in the draft of 2026-12-31. The brand and model screen changes only as ISW-128 and the texts of the draft say
- [ ] #10 Each box offers what fits it: Replace, or Add a firmware where nothing is, and after a choice Change it, and Keep or Leave it empty. Another version opens Current, Previous and Nightly. Both can be replaced in one go
- [ ] #11 A name is changed in the drawn menu, by a click on it
- [ ] #12 The texts are the ones the maintainer settled in the draft of 2026-12-31: plain words, no text twice on a screen. Why a model does not work is said when it is picked, and in no list
- [ ] #13 Another browser or a phone is told to use Chrome, Edge or Firefox on a computer, and can copy the link (FR-025)
- [ ] #14 Each screen was put beside the mock, and each difference has a yes from the maintainer or from whoever they name for it
- [ ] #15 A reader that answers late when the page connects gets a second try by itself, and the page says so
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Not in the draft and not agreed, so not to be built without asking the maintainer: what another browser says after a skipped backup and a cut; a second try when the reader answers late; a list of kept backups and a way to delete them; the file name on the last screen as a link; skipping the backup in the command line.

Settled by the maintainer on 2026-12-31, after the note above: the second try, the list with Delete and the link on the file name are in the mock now. Not to be built: words for another browser after a skipped backup and a cut, and skipping the backup in the command line. A version that ran only in the emulator gets no line. A closed list of ports and an empty one get the same text, because a browser does not tell them apart.
<!-- SECTION:NOTES:END -->
