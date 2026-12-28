---
updated_date: '2026-12-28T12:17:17Z'
id: decision-10
title: Keep install out of the default build until it was tried on a reader
date: '2026-12-28T12:17:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Principle II: a write is offered to nobody before its way back was tried. The repository is public. From ISW-20
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
install is on main behind the Cargo feature 'install'. The default build has neither the command nor a write command of esptool. The feature goes away after a try on a reader has worked
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Nobody runs it by accident. CI tests both builds
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
On main and in the default build, with a warning: a stranger could run it untried. An open pull request until the try: the work that builds on it would wait
<!-- SECTION:ALTERNATIVES:END -->

