---
updated_date: '2026-12-29T22:05:35Z'
id: decision-20
title: Set up both slots with one list of writes
date: '2026-12-29T19:37:43Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The web installer has to bring two new firmwares in one piece of work, with one backup and one yes. From specs/002-web-installer/research.md
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The shared rules get one plan, set-up: for each slot keep, or a new firmware. It joins the lists of install and add, in an order in which a whole firmware starts after each write but those of the loader and the table. The command line gets it as a command. install and add stay, as cases of it.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
One backup covers all of it, and a cut goes on from it. The order has more cases than the two lists had, and each is tried in the emulator.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Run install, then add, each with its own backup and yes: two long reads, and an owner who stops in between has something they did not ask for. Write both slots before the loader: then nothing starts for a while.
<!-- SECTION:ALTERNATIVES:END -->

