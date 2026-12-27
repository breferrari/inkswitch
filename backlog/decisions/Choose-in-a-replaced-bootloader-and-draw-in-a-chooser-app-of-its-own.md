---
updated_date: '2026-12-27T22:36:27Z'
id: decision-1
title: Choose in a replaced bootloader and draw in a chooser app of its own
date: '2026-12-27T22:28:26Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From specs/001-boot-chooser/research.md, questions 1 and 5. The stock bootloader skips its button options on a wake from sleep, which is how the reader normally starts, and a bootloader has 32 KB and no display driver.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The bootloader reads a button and a record and starts a slot. A chooser app in a factory partition draws, reads the card and repairs.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Two images to build and test. No hosted firmware's update can target the chooser app. One more image load when the chooser opens.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Draw in the bootloader: does not fit 32 KB. A chooser inside a hosted firmware: needs a changed build, against principle I.
<!-- SECTION:ALTERNATIVES:END -->

