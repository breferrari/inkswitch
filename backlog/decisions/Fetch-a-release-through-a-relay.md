---
id: decision-29
title: Fetch a release through a relay
date: '2026-12-31T11:56:49Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The owner had to download each firmware and give the file to the page, as decision-23 has it. The maintainer found that tedious on their reader. A page may read GitHub's list of releases, and not the files. Decided on 2026-12-31.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The page may fetch a release through a relay of inkswitch's own. The relay passes the file on and keeps nothing. The page compares it with the checksum in the project's own list. A file that the owner picks stays possible.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The project runs one service. Its host sees the network address and which file is asked for. It goes online only with the maintainer's own yes.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Host copies of the releases: against principle I. Only links: what there was.
<!-- SECTION:ALTERNATIVES:END -->

