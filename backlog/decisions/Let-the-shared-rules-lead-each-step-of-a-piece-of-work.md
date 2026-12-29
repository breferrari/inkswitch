---
updated_date: '2026-12-29T22:05:36Z'
id: decision-21
title: Let the shared rules lead each step of a piece of work
date: '2026-12-29T19:37:45Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The command line and the page have to compare, write and stop in the same way. Today the core gives a list, and the command line has the loop around it. From specs/002-web-installer/research.md
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The core has the loop too. It asks for one thing at a time: whether a range holds certain bytes, the bytes of a range, or a write, and is told the answer. It says when to stop, and what state the reader is in. For the command line these are esptool's verify-flash, read-flash and write-flash, as today.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The page cannot leave out a check. The loop is tested without a reader. The command line's loop, which wrote to a reader, becomes new code: a test holds the calls of esptool, their arguments and their order the same before and after, in a pull request of its own. With that, install, add, update and restore stay in the normal build, and the first write on a reader afterwards is noted as the first.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
A second loop in the page, held to the first by tests: two places where a check can be missing.
<!-- SECTION:ALTERNATIVES:END -->

