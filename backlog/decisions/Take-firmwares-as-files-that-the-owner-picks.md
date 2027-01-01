---
superseded_by: decision-29
updated_date: '2026-12-31T13:29:27Z'
id: decision-23
title: Take firmwares as files that the owner picks
date: '2026-12-29T19:37:51Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The releases on GitHub and the maker's stock firmware cannot be fetched by a page. Asked on 2026-12-29 with the spec 002-web-installer, and the maintainer approved it.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The page links to the file at the project that releases it. The owner downloads it and gives it to the page, which finds out which one it is. The page reads lists of releases only from api.github.com. For CrossPoint's nightly and the stock firmware it shows a link without the newest version.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
No server of inkswitch's own, and nobody has to agree. The owner has one more step for each firmware.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Fetch from a project that agreed, or through a small server of inkswitch's own: a later step. Read the lists of crosspointreader.com and api-prod.xteink.cc too: they let other pages read, and nobody was asked.
<!-- SECTION:ALTERNATIVES:END -->

