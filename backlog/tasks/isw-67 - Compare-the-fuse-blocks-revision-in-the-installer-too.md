---
id: ISW-67
title: Compare the fuse block's revision in the installer too
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T02:40:39Z'
updated_date: '2026-12-29T11:51:52Z'
field_updated_at:
  status: '2026-12-29T11:51:52.110Z'
  assignee: '2026-12-29T11:51:52.110Z'
labels:
  - finding
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-39
references:
  - specs/001-boot-menu/contracts/installer-cli.md
ordinal: 59000
workflow_history:
  - at: '2026-12-29T02:40:44Z'
    status: To Do
  - at: '2026-12-29T11:51:52Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The loader refuses an image that asks for another revision of the chip's fuse block. The menu compares it before it writes a slot (ISW-17). add and restore --other-reader compare only the revision of the chip. So they can write a firmware that the loader then does not start. Found in the review of ISW-39, as a follow-up of ISW-45. The value is in two fuse registers of the ESP32-S3, and the installer reads fuse registers already in check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test case has an image for another revision of the fuse block, and add refuses it before anything is written
- [ ] #2 restore --other-reader refuses a backup with such a firmware
- [ ] #3 Installer and menu give the same answer for the same test data
<!-- AC:END -->
