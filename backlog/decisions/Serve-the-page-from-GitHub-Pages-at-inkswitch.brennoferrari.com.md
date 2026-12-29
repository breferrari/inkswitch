---
updated_date: '2026-12-29T22:18:32Z'
id: decision-25
title: Serve the page from GitHub Pages at inkswitch.brennoferrari.com
date: '2026-12-29T22:07:58Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The spec of the web installer left open where the page is served from. From specs/002-web-installer/spec.md, "Decided by the maintainer", the fifth point.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
GitHub Pages serves the page from this repository, at inkswitch.brennoferrari.com. The maintainer switches it on when the page is ready for the public.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Nobody runs a server. A browser gives the right to a USB port to a whole address, so an address of its own shares it with no other page. The maintainer adds one DNS entry. Pages sends no headers of our choice: the policy stands in the page itself, which cannot forbid other sites to embed it. How the page meets that is part of the task that puts it online.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
A path under brennoferrari.com, which shares its rights with the other pages there. A host that sends headers, which is one more account to look after
<!-- SECTION:ALTERNATIVES:END -->

