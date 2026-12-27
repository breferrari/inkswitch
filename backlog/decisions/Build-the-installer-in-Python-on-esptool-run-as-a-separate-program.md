---
id: decision-3
title: Build the installer in Python on esptool run as a separate program
date: '2026-12-27T22:28:30Z'
status: proposed
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From specs/001-boot-chooser/research-installer.md, question 2. esptool 5.7.0 is the only release found with the fixes for reading to the end of a 16 MB flash, and it is GPL. inkswitch is MIT.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The installer is Python and runs esptool 5.7 or later as a program the user installs. It is not bundled and not imported.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The user needs Python and esptool. The installer parses a program's output, so it pins the versions it was tried with.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
espflash as a Rust library, MIT or Apache: its 4.7.0 release lacks fixes that are only on its main branch, and it can burn fuses. esptool-js in a browser: Chromium only, and a web page is a second thing to host.
<!-- SECTION:ALTERNATIVES:END -->

