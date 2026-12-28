---
updated_date: '2026-12-28T10:22:53Z'
id: decision-9
title: Tell of an overwritten firmware when the menu opens next
date: '2026-12-28T10:22:52Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
FR-014 said that damage by an update is detected at the next start. The menu app is what notices it, and a wake or a restart goes past the menu. From ISW-15
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
An update restarts straight into the updated firmware. The menu names the firmware that was overwritten when it opens next, after a power cycle or a reset.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
An owner who only reads and lets the reader sleep may learn of it weeks later. The README says that an update overwrites the other firmware.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Open the menu once right after such an update: it gets in the way of the update's own restart, and the loader needs more code to notice the change. The firmware is gone by then in either case.
<!-- SECTION:ALTERNATIVES:END -->

