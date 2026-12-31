---
id: ISW-125
title: Join the look and the choice on one screen
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:56:20Z'
updated_date: '2026-12-31T16:32:49Z'
field_updated_at:
  status: '2026-12-31T16:18:07.849Z'
  assignee: '2026-12-31T13:44:43.133Z'
  content: '2026-12-31T16:32:49.401Z'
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
  - at: '2026-12-31T13:37:18Z'
    checked: {ac: [8]}
  - at: '2026-12-31T13:37:21Z'
    checked: {ac: [13]}
  - at: '2026-12-31T13:44:43Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T13:52:02Z'
    unchecked: {ac: [8]}
  - at: '2026-12-31T16:17:59Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 13, 14, 15]}
  - at: '2026-12-31T16:18:07Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page. The page shows what is on the reader and asks for the new firmwares on the same screen, before a backup. The question on the model gets the title Connect your reader. The look of the page stays as it is: only steps and text go. Asked for by the maintainer on 2026-12-31 after a run on their reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 From the connected reader to the choice there is one screen
- [x] #2 The drawn reader shows the firmwares that the reader will have
- [x] #3 The brand and logo at the top lead to the first screen. While the reader is copied or written they do nothing
- [x] #4 A quiet link beside Cancel leads to the restore of a backup
- [x] #5 A version that was not tried with inkswitch says so in one line under the version, and one that was says nothing
- [x] #6 A locked reader, a firmware for another model and a later inkswitch take the place of the screen with what is on the reader, in the same layout: a title with what was found, one sentence, one button. A damaged firmware says so in its box, with Replace beside it
- [x] #7 The footer is the one of the coming-soon page, with the copyright line. Version, commit, checksums and licences are folded under About this version, and nothing of today's footer is lost
- [x] #8 No screen has another layout than in the draft of 2026-12-31. The brand and model screen changes only as ISW-128 and the texts of the draft say
- [x] #9 Each box offers what fits it: Replace, or Add a firmware where nothing is, and after a choice Change it, and Keep or Leave it empty. Another version opens Current, Previous and Nightly. Both can be replaced in one go
- [x] #10 A name is changed in the drawn menu, by a click on it
- [x] #11 The texts are the ones the maintainer settled in the draft of 2026-12-31: plain words, no text twice on a screen. Why a model does not work is said when it is picked, and in no list
- [x] #12 Another browser or a phone is told to use Chrome, Edge or Firefox on a computer, and can copy the link (FR-025)
- [x] #13 Each screen was put beside the mock, and each difference has a yes from the maintainer or from whoever they name for it
- [x] #14 A reader that answers late when the page connects gets a second try by itself, and the page says so
- [x] #15 If the list of versions cannot be had, the page says so where it would be, in the words of the mock, and a file of the owner's own still goes. A firmware that cannot be fetched belongs to ISW-124
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Mock first. It shows no state in which something is wrong. Put each of these into it, in the layout of its other screens, and get a yes to the words: a locked reader, one that looks like another model, a firmware for another model, a newer inkswitch, a part of inkswitch, a reader that does not answer; a damaged firmware and one that cannot stay, in its box; a list that did not come; a file that is damaged, for another model, or not the one that was chosen; a name that the menu cannot show. Build nothing of it before.
2. web/page/board/: one folder for the screen. state.js draws nothing and decides nothing that the rules decide: it holds for each slot what is there, what is chosen, which version, which file, which name, and what is still missing. draw.js draws it, changes.js the folded list, steps.js asks GitHub, reads the files with the rules and redraws. place() of choice.js stays, and says which file goes where. What is left of choice.js, choose.js, firmwares.js and overview.js goes.
3. The drawn reader shows the menu as it will be, with a field on each name. The rules check the names, as today.
4. The reader stays connected from the look on. Until ISW-126 and ISW-127 the button leads to the backup, the list and the typed yes of today, without the step for the names. The build that cannot write says so after the backup, as today.
5. A late answer of the stub gets one more try, in web/reader, with the line of the mock.
6. The logo leads to the first screen. While the reader is read, copied or written it does nothing. Else it restarts the reader first.
7. Tests: state.js without a browser, for each case of the slots and the files. The screen with a made chip, in Chromium and Firefox. Each state beside the mock by its pictures.
8. Before the screen: a test with a made reader that has an older build of inkswitch, to see whether a set-up leaves its loader and menu app without a word. What the page then says needs a yes.
9. From "The page can't read your reader" nothing leads to a write. On "This doesn't look like ..." a backup of another reader is refused: a test holds it.
10. The late first answer that arrives after the second try began has a test too. The second try was never seen on a reader: it goes on the list of ISW-92.
11. The pull request says which tests of the old screens went and which carried over, and that the steps behind the button are still the old ones. The emulated set-up and restore run again in Chromium and in Firefox.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Not to be built without asking the maintainer: words for another browser after a skipped backup and a cut, and skipping the backup in the command line. A version that ran only in the emulator gets no line. A closed list of ports and an empty one get the same text, because a browser does not tell them apart. All else that was open is in the mock.

Tried with a made reader, in `installer/core/tests/setup.rs`: when the reader has another build of inkswitch, a set-up writes the slot and the record alone. Its loader and its menu app stay, and nothing says so. An update would replace both. What the page does then is open.

No version of inkswitch is released, and the record has had one format from the start. Before the first release somebody decides between three: a set-up updates inkswitch too, which adds the write of the loader to it, or the page says that it is older and offers the update by itself, or it refuses until updated. For each released build: does it start what a set-up of today wrote?

Seen on 2026-12-31. Beside the mock by their pictures, in light, dark and at phone size: the choice, both boxes, the versions, one firmware, a damaged one, a slot that a cut left, nothing that starts, the lists that did not come, each file that does not go, equal names, and each screen that stops. The same, but for what is not built yet: Skip the backup (ISW-121), Everything that changes (ISW-127), the fetch (ISW-124). Not compared by a picture: the stock firmware that cannot stay, whose words are in choose.test.mjs. The criterion on a firmware that cannot be had went to ISW-124, which has it.

On the emulated chip in Chromium: the page with the command line in 4 cases, the restore in 10, the set-up in 10. A second try at a late reader was seen with a made chip only.

From the review of the pull request, on 2026-12-31. The maintainer said yes to a title of its own for a damaged table without parts of inkswitch, "Your reader needs a repair", and to the change of the contract. A flash that cannot be read is told from a damaged table. An error of the look at the reader goes to the console. In a build that cannot write, this screen and the one of a set-up that was cut off have no button for the restore yet.
<!-- SECTION:NOTES:END -->
