---
superseded_by: decision-4
updated_date: '2026-12-27T22:58:08Z'
id: decision-3
title: Build the installer in Python on esptool run as a separate program
date: '2026-12-27T22:28:30Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From specs/001-boot-menu/research-installer.md, question 2, and research-installer-stack.md. esptool 5.7.0 is the only release with every fix for this reader, and it is GPL. A web page is what owners of these readers use, but a full 16 MB read in a browser is not proven on this reader, and the backup is what the safety of every write rests on.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The first installer is Python and runs esptool 5.7 or later as a separate program, behind a fixed list of its commands. A web installer is the next feature, 002, built against the same contract and test data. It starts when the installer's story passes on a reader, and the browser read it depends on is proven in phase 1 of this feature, not later.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The first users need Python and esptool. The contract and its test data are written so that a second installer can be checked against them. Feature 002 has its task from the start, so it is on the board and not a promise.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Web page first: the backup in a browser is the unproven part. Rust on espflash: its release lacks fixes that are on its main branch, and unsigned binaries warn on macOS and Windows. One Rust core for both: no browser transport exists for it.
<!-- SECTION:ALTERNATIVES:END -->

