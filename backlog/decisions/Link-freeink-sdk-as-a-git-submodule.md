---
id: decision-12
title: Link freeink-sdk as a git submodule
date: '2026-12-29T00:16:14Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The boot menu draws with freeink-sdk's display code. It came from ISW-53.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
menu/freeink/sdk is a git submodule at one commit of Free-Ink/freeink-sdk. The maintainer decided it on 2026-12-29.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
A clone needs 'git submodule update --init' before the menu app is built. A build of an old commit needs that repository, or a fork of it. What principle V says about linked code that names readers is not decided here.

<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
A copy of the 24 files with their sums: builds without the other repository, but puts 12,000 lines of other code here, updated by hand.
<!-- SECTION:ALTERNATIVES:END -->

