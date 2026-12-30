---
id: ISW-116
title: Put a preview of the page online
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-30T12:54:13Z'
updated_date: '2026-12-30T13:26:25Z'
field_updated_at:
  status: '2026-12-30T12:54:34.008Z'
  assignee: '2026-12-30T12:54:34.008Z'
  content: '2026-12-30T13:26:25.103Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 101000
workflow_history:
  - at: '2026-12-30T12:54:15Z'
    status: To Do
  - at: '2026-12-30T12:54:34Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T12:55:37Z'
    checked: {ac: [2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A first look at the page at inkswitch.brennoferrari.com, before it can write to a reader. It shows what is on a reader, saves the backup and leads through the choice. ISW-103 is the page that installs.

A workflow that is started by hand takes the page that CI built and tested on main, and gives that same folder to GitHub Pages. So the served files are the tested ones, and the loader and the menu app in them are of one run.

The maintainer verifies the address for the account and switches Pages on. The DNS entry comes after that.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The workflow publishes the folder that CI tested for that commit of main, and nothing that was built again
- [x] #2 It is started by hand only, and it has no way to switch untried on (FR-009)
- [x] #3 The first step says that the page is a preview and cannot change a reader yet, with the way that can
- [ ] #4 The maintainer said yes to a preview before the page can install
- [ ] #5 The address is verified for the maintainer's account and set in the repository before the DNS entry is made
- [ ] #6 The page opens over https, and each served file has the hash of the tested one
- [ ] #7 The workflow gives out a page that asks for a port only at an address of its own, never under a path of another site (decision-25), and stops without it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. ci.yml: the job that builds and tests the page keeps the tested folder as an artifact.
2. publish.yml: started by hand, on main only. It looks for the finished run of ci on that same commit, takes its page, prints the hash of each file, and gives the folder to Pages. It builds nothing.
3. The first step of the page says that this is a preview. ISW-97 takes the sentence away.
4. After the maintainer's steps: publish, and compare each served file with the tested one.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To do here: name the actions of publish.yml by their full commit, because this job is the one that can publish. And web/soon.mjs names the first model with a profile; a second one needs a choice there, or that page is gone by then.

The versions in the drawn menu of web/soon.mjs are the ones that were tried, not the newest: say so there.

To correct here too: the description and criterion 5 of ISW-117 still name brennoferrari.com/inkswitch, and the page is at inkswitch.brennoferrari.com. And say in web/soon.mjs that icons/card.png was made by hand, so it keeps its versions when the data changes.
<!-- SECTION:NOTES:END -->
