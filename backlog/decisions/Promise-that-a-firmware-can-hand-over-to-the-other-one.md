---
updated_date: '2026-12-29T11:51:11Z'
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
When a firmware names the other slot in otadata with the state UNDEFINED and restarts, the loader starts the other one, and the menu never calls that an update. The page for firmware makers says so as a promise. Opening the boot menu from a firmware is not promised.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The loader and the menu keep this in later versions. The cases in tests/emulator/keys.py hold it. It costs no code.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Promise nothing, and say only what happens now: nobody could build a button on that.
<!-- SECTION:ALTERNATIVES:END -->

