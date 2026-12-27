---
updated_date: '2026-12-27T22:58:07Z'
id: decision-4
title: >-
  Put the installer's logic in one Rust core under the command line and the
  browser
date: '2026-12-27T22:58:07Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From specs/001-boot-menu/research-installer-stack.md and decision-3. A web installer written apart from the command line would have its own copy of the rules that keep a reader safe. No library runs the serial protocol both natively and in a browser, and a flasher of our own is the wrong thing to own.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The rules are one Rust crate with no access to hardware: which reader this is, when to refuse, what is written where, that no write comes before a checked backup, and the fixed list of operations, none of which can write a fuse. It compiles to a native program and to WebAssembly. Under it, an adapter only moves bytes: esptool 5.7 or later as a separate program for the command line, esptool-js for the web page.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The web installer is a second front end on tested rules, not a second installer. One binary per system, unsigned at first, so macOS and Windows warn. The record's format exists in C for the loader and in Rust for the installer, kept in step by shared test data. The first installer takes longer than a script would.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Python on esptool (decision-3): quicker, but the web page would be a rewrite. A Rust flasher of our own on a transport that also runs in a browser: we would own the serial protocol. espflash as the native adapter: its release lacks fixes that are on its main branch; it can take the place of esptool behind the same adapter later.
<!-- SECTION:ALTERNATIVES:END -->

