---
updated_date: '2026-12-29T22:05:37Z'
id: decision-22
title: Build the page from plain files without a framework
date: '2026-12-29T19:37:48Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The page needs a user interface, the shared rules as WebAssembly, and esptool-js. From specs/002-web-installer/research.md
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
HTML, CSS and JavaScript modules as they are in the repository. wasm-bindgen makes the interface to the rules. A script puts the files together, with the loader, the menu app and a hash of each file. No bundler and no framework.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
What the browser runs can be read in the repository, and a build is the same twice. The page draws its few states itself.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
React or Svelte with a bundler: more packages between the source and what writes to a reader, for one page.
<!-- SECTION:ALTERNATIVES:END -->

