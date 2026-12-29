---
id: ISW-108
title: Say in the installer how the stock firmware sleeps
status: To Do
assignee: []
created_date: '2026-12-29T22:52:31Z'
updated_date: '2026-12-29T22:53:31Z'
field_updated_at:
  content: '2026-12-29T22:53:31.575Z'
labels: []
milestone: 002-web-installer
dependencies: []
references:
  - docs/proofs/two-firmwares-on-a-reader.md
  - specs/001-boot-menu/spec.md
ordinal: 94000
workflow_history:
  - at: '2026-12-29T22:52:32Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Under inkswitch XT Licorice opens the boot menu after each long press of Power, because the reader is off then. With its Power button set to a short press it sleeps, and wakes into itself. The maintainer tried both on 2026-12-29. The guide says it already. The page has to say it at the end of a set-up with this firmware, as data and not in the code. It comes after ISW-97, which builds that end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 releases.toml has a field for what an owner should set in a firmware, and the page shows it at the end (FR-014, principle V)
- [ ] #2 The words name the setting as the firmware does
<!-- AC:END -->
