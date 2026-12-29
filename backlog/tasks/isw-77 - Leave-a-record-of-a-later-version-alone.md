---
id: ISW-77
title: Leave a record of a later version alone
status: To Do
assignee: []
created_date: '2026-12-29T15:24:35Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 66000
workflow_history:
  - at: '2026-12-29T15:24:37Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A menu app that finds only records of a later version takes that for no record, and its next writes destroy both. Today the format is version 1, so nothing meets that. The first version 2 will, on each reader that is stepped back to a build from before it. Tried on 2026-12-29 with a version 2 that was then dropped: after two choices in the menu app of 9ec12a5, the owner's names and the overwritten firmware were gone. The cheapest moment to change the rule is before the first release. decision-5 says the opposite today, so its replacement is the maintainer's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer chose whether decision-5 stays
- [ ] #2 If not: a menu app that finds only later records writes none, and one beside its own never writes over the later one, tried in the emulator
- [ ] #3 A choice still starts what was chosen
<!-- AC:END -->
