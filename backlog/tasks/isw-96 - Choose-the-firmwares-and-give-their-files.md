---
id: ISW-96
title: Choose the firmwares and give their files
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:54Z'
updated_date: '2026-12-30T16:02:56Z'
field_updated_at:
  status: '2026-12-30T16:02:56.273Z'
  assignee: '2026-12-30T05:36:54.313Z'
  content: '2026-12-30T16:02:56.273Z'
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
  - at: '2026-12-30T05:36:54Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T06:06:09Z'
    checked: {ac: [1, 2, 3, 4, 5, 6]}
  - at: '2026-12-30T16:02:56Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and web/releases.js, with the object File in installer/web.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One or two new firmwares can be chosen, and nothing is chosen beforehand (FR-015)
- [x] #2 The newest version is read from api.github.com alone. The others have a link to their project (FR-016)
- [x] #3 Several files at once are told apart by the page, and each is compared with the project's checksum where there is one (FR-017)
- [x] #4 A file for another model, one too long, and one that is no firmware are refused with the reason
- [x] #5 The page works without an answer from GitHub
- [x] #6 No firmware of a project is served by the page (FR-018)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
On top of the branch of ISW-90, because the choice follows the backup. The pull request waits for that one.

1. installer/core/src/picked.rs: what a picked file is. An app or a full package, whether it fits this reader, whether GitHub's list has its sum for this model or for another one, and whether it is one that was not seen to work. The refusals are those of add, package and releases::not_seen, in their words. They go by the bytes, the sum and the firmware's own name and version, never by the name that the owner gave. In releases.rs: the newest file for a model in a project's list. A version before a release is never the newest.
2. installer/web: the object File of the contract, made by Check, which knows the chip's revisions. Lists gives the newest file of each project, and says of each project whether its list came. That is row 5 of question 1 on ISW-90: nothing of it merges before the answer, and contracts/ stays as it is.
3. web/page: choice.js holds what was chosen and what may follow, and draws nothing. choose.js draws it, as in the approved draft: how many, which one goes, which ones. Nothing is chosen beforehand. files.js has the links to the projects and takes the files, dropped or picked, all at once.
4. A file whose sum is in the list goes to the firmware that the sum names. The sum is GitHub's, of what the project put there, and the page calls it that. The approved research.md of 002 counts it as the published one: the column "Checksum published" says "SHA-256, in the API". What decides is the firmware that the owner picked, and nothing in the file: a project with a list has sums, and a file that none of them names is refused under its name. A firmware without a list, such as a nightly, has none, and takes the file that is left. A changed release that is given as a nightly passes there too. So the page says that nothing was compared, only that the file is whole.
5. If GitHub did not answer, the page says that it could not compare, and never that there is no sum. The owner can ask again, or give the file as one of their own. The choice then has no versions, and the link goes to the project. GitHub answers 60 times an hour for one address, so this case is tested first.
6. The page asks api.github.com alone, for the lists it asks for already (FR-022). The test of the boundaries holds it to that. The link to a file is built from the repository in the data, the tag and the name. A tag or a name with anything but letters, digits and . _ + - in it counts as no answer. The page fetches no firmware (FR-018).
7. What may be kept is said by releases::not_seen and by the refusals of setup. The choice asks them, so a reason shows there at once with the way that there is (FR-021), and not later.
8. The step ends where the list and the yes begin (ISW-97): until then the page says that it cannot write.
9. No logos: docs/research/2026-12-30-logos.md.
10. Tests first: the rules in installer/core/tests/picked.rs, with a file that was not seen to work and is given under another name and as the owner's own; the choice under Node; the steps in both browsers.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Logos: docs/research/2026-12-30-logos.md. CrossInk's is not clear, so it stands as text. CrossPoint gives a black and a white mark, not to be recolored or redrawn, for "articles, videos, and partner pages": whether this page is one is for the maintainer to say. XT Licorice stands as text.

Evidence, on a made chip in the built page: web/test/choose.test.mjs (1 to 6), web/test/choice.test.mjs (1, 3), installer/core/tests/picked.rs (2, 3, 4), web/test/boundaries.test.mjs (6).
Not checked: a real browser with a real file of each project, and a reader.
The task stays In Progress until question 1 here and question 1 on ISW-90 are answered: Lists gives the page more than the contract says.

What goes by the name of the choice, and what by the file: the choice gives the place and nothing else. A file that a checksum names has that name on the screen, also in the place of an own file. One that calls itself another known firmware does not take the place by itself. A second file of the same firmware takes the place of the first, and the page says so.
The new words on the page, and pictures of the steps, are for the maintainer to see before the merge.

Versions, asked for by the maintainer on 2026-12-30: one card for each firmware, and below it its current version, the previous one and the build of the night, as far as there are such. The current one is picked with the card. Versions from before a release are left out. Licorice has one version, because the maker's list names only the latest one. With two new firmwares, both can be versions of the same.
A list with every earlier release was built and tried too. The maintainer preferred the three: they are seen at once, and an older file can still be given as the owner's own.
A file of another version than the chosen one is not taken in its place: the page says which one it is, and it can be taken as the owner's own.
Earlier releases were not tried under inkswitch, except those that profiles/releases.toml names. FR-020 has the page say so before the yes, which is ISW-97.

Proposed, for the maintainer's yes, because the approved text says 'newest':
- specs/002-web-installer/contracts/rules-for-the-page.md, row Lists: 'and the newest file of a firmware with its version, size and address' becomes 'and the current version of a firmware, the previous one and the build of the night, each with its size and address'.
- spec.md, FR-016, after 'It MUST show the newest version and link to its file where it may read the project's list (FR-022)': 'It MUST offer the release before it too, and a build of the night where the project gives one.'

The maintainer said yes to both sentences on 2026-12-30: the page offers the current version, the one before it, and a nightly where the project has one. FR-016 and the row Lists say it now. The row says 'where the project's list gives them', because CrossPoint's nightly is in no list that the page may read.

The maintainer approved the final words of FR-016 and of the row Lists on 2026-12-30.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T05:36:55Z

> If GitHub did not answer, may a file be taken under a project's name by the owner's word? FR-017 does not have this case. Planned: no. The page says that it could not compare, and the owner can ask again or give the file as one of their own. The other choice: yes, and the page says that it could not compare.

Answered 2026-12-30T16:02:44Z

> No, as built, by the maintainer on 2026-12-30. The page says that it could not compare, and the owner can ask again or give the file as one of their own.

### Q2

Asked 2026-12-30T06:17:50Z

> May contracts/rules-for-the-page.md get these rows too? They are what this task gives the page beside the rows in question 1 on ISW-90. None of them gives a write. (1) `Check` looks at a file of the owner, and gives the `File`. It refuses one that is too long by its length, before it is read. (2) `File` also says: the version, whether the firmware was taken out of a full package, and whether it has a hash. A refusal of it includes a version that was not seen to work. (3) The report's slots also say why nothing can be chosen now, `against`, and why the firmware in a slot cannot be kept, `cannot_stay`. Both are refusals that install and set-up have already, said earlier. (4) `Lists` also says: which lists did not come, the newest file with its version, size and address, the page of a project, whose file one is by its checksum, what the list says of a file, and whether a file calls itself another known firmware. Recommended: yes to all, because the page would have to know these rules itself otherwise.

Answered 2026-12-30T10:37:39Z

> Yes to all four, by the maintainer on 2026-12-30.
<!-- SECTION:QUESTIONS:END -->
