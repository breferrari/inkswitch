---
updated_date: '2026-12-29T11:54:13Z'
id: decision-19
title: Promise that a firmware can hand over to the other one
date: '2026-12-29T11:50:59Z'
status: accepted
source_question: ISW-60#q1
answer_promotion: 7aeec383-cff4-4d4c-a8dc-248a5ae8a130
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
A firmware may want a button of its own that starts the other one. From ISW-60
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
When a firmware writes a valid otadata entry that names the other slot with the state UNDEFINED, and restarts by software, the loader starts the other one if a whole firmware is there, and opens the menu if not. The menu does not call that an update, unless the slot was written too. The page for firmware makers says so as a promise. Opening the boot menu from a firmware is not promised.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The loader and the menu keep this in later versions. The cases in tests/emulator/keys.py hold it. It costs no code.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Promise nothing, and say only what happens now: nobody could build a button on that.
<!-- SECTION:ALTERNATIVES:END -->

