---
updated_date: '2026-12-29T11:32:56Z'
id: decision-18
title: Leave what firmwares do to each other's files to their projects
date: '2026-12-29T11:32:49Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
CrossInk is a fork of CrossPoint and uses its folder and files on the card. So it takes over a Home button setting that means something else there, loses its note in the shared state.json, and stores passwords in a form that CrossPoint does not read. The same happens without inkswitch, to whoever changes from one to the other with one card. From ISW-55
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
This is the firmware's to solve, and not a fault of inkswitch. inkswitch changes no firmware and none of its files. The README does not warn of it up front. It links the page that tells an owner what happens and what to do, and the page says whose behaviour it is. A fault that a project can mend is reported there.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
An owner may still meet it first with inkswitch, because switching is easier. The page and the words of add stay for that.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
A warning at the top of the README: it would present the behaviour of one firmware as a limit of inkswitch. Folders of their own for each firmware: that needs a changed firmware, which principle I rules out.
<!-- SECTION:ALTERNATIVES:END -->

