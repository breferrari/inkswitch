# Research: Web installer

Looked up on 2026-12-29. Nothing here was tried on a reader. What was run in the emulator says so.

## Where the firmwares for the X4 Pro come from

| Firmware | List a page can read | File | Checksum published |
|---|---|---|---|
| CrossPoint, release | [GitHub's API](https://api.github.com/repos/crosspoint-reader/crosspoint-reader/releases) | GitHub release, `crosspoint-2.1.0-x4pro.bin` | SHA-256, in the API |
| CrossPoint, nightly | `crosspointreader.com/api/build/latest`: commit, version | `crosspointreader.com/api/build/firmware?device=x4pro` | none found |
| CrossInk | [GitHub's API](https://api.github.com/repos/uxjulia/CrossInk/releases) | GitHub release, `firmware-x4-pro-v2.1.0.bin` | SHA-256, in the API |
| Stock, XT Licorice | [Xteink's list of full packages](https://api-prod.xteink.cc/api/v2/public/firmware/full-packages/latest?model_code=ESP32S3_X4_TL&lang=en). Other pages may read it | the link in that list, 6,512,448 bytes. Offered to owners on [Xteink's page](https://www.xteink.com/pages/firmware) | the fields are there and empty |
| HA Paper | GitHub's API | several files, and a table of its own (ISW-66) | SHA-256 |

- **A page can read GitHub's list and not the files:** the list allows other pages, the file downloads do not. The list allows 60 questions an hour from one address.
- **Xteink's file cannot be fetched by a page either:** its server sent no permission for other pages.
- **CrossPoint's server does allow other pages,** for the release and the nightly. The release there is byte for byte the one on GitHub. A header is not the project's yes to carrying another installer's downloads. A link needs neither.
- **Xteink's updates are encrypted.** The full package is not. So the full package is the source, and nothing is decrypted.

## Xteink's full package

Version 26102901, SHA-256 `25510670dc60c5ea87835ffe74efeb52af5e369c04dc9fa9f183cab61ebf66d0`. It holds a loader, a table with two slots of 0x7E0000, an empty `nvs` and `otadata`, and one app at 0x10000. The app was built with ESP-IDF 6.1 and carries a checksum and a hash of its own, both right.

Written as it is, it would replace inkswitch's loader and table. So only the app is taken from it.

## The stock firmware under inkswitch, in the emulator

eink-qemu 0.12.2, machine `x4pro`, the loader and menu of commit `d4989c3`, empty settings, CrossPoint 2.1.0 in the other slot. For Licorice Power was held for 3 seconds after the menu was ready. For 7.6.8 it was 4 seconds, and only 1 in the first slot.

| Firmware | As shipped | First slot | Second slot |
|---|---|---|---|
| XT Licorice 26102901 | draws its first screen | the same picture, dot for dot | the same picture, dot for dot |
| the one before, 7.6.8 | draws its first screen | runs, and no picture of it was seen | runs, and no picture of it was seen |

- Licorice wrote `nvs` and `littlefs`, and nothing else under inkswitch.
- 7.6.8 is an older stock version, not from Xteink's page, for this test only. It starts and its log is the same from both slots. As shipped it draws, whether the 80 KB partition is named `littlefs` or `spiffs`, so the name is not the reason. Under inkswitch it starts after a software restart and after the menu used the panel. Which of the two matters is not known.
- Two names of that partition are in the field: a reader updated from an earlier stock version is reported to keep the older table, where it is `spiffs`.
- Licorice sleeps when Power is held and wakes with Power, from both slots. On a reader a long press turns it off, and a short one, if set, is the sleep: [see the proof](../../docs/proofs/two-firmwares-on-a-reader.md#the-stock-firmware-in-the-second-slot). The loader says "wake", the menu does not open, and Licorice draws again. A reset opens the menu. Once each, with its first screen open and no book.
- Not tried: the update of Licorice from under inkswitch, a book in it, a reader with settings, the other panels.

## The models for the picker

The 16 models of [CrossPoint's list](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca/src/lib/devices.ts). The chips are those of [its page](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca/src/pages/install/FlashTools.jsx). By the sources read, all have 16 MB of flash. Nothing here was seen on a reader but the X4 Pro.

| Model | Chip | What inkswitch would need |
|---|---|---|
| Xteink X4 Pro | ESP32-S3 | supported |
| Xteink X4C | ESP32-S3 | a menu app for its pins and keys, its stock table, and a way to tell it from the X4 Pro |
| Seeed Sticky, M5Paper S3, M5 PaperMono, LilyGo T5, Metalio E-INK4, EEGO A4, Waveshare 3.97, MindReset Read Pico | ESP32-S3 | a menu app for the panel and keys of each, and its stock table, which was not found |
| BOOX Picco | ESP32-S3 | two firmwares of other projects, and a restore to the maker's own ([decision-30](../../backlog/decisions/Support-the-BOOX-Picco-with-two-firmwares-of-other-projects.md)). What it needs and what is not known: [the note](../../docs/research/2026-12-31-boox-picco.md) |
| Xteink X4, X3 | ESP32-C3 | a loader for that chip too |
| M5Paper v1.1 | ESP32 | the same, and its loader is at 0x1000 |
| Metalio E-INK4 Plus | ESP32-S31 | the same, at 0x2000. Whether ESP-IDF 5.5.5 can build it was not checked |
| OnePage | ESP32-C61 | the same. Not checked either |

- **The X4 Pro and the X4C cannot be told apart by chip, flash size or USB ids.** Their pins differ: the panel has DC, reset and busy on 18, 14 and 6 on the one, and on 14, 10 and 18 on the other. Pins that are keys on the X4C are outputs on the X4 Pro. So before the X4C is supported, something has to be found that can be read and differs. Until then the owner's choice and a look at the reader are the only guard.
- **Some readers of Xteink are reported to have USB flashing closed,** by [CrossPoint's page](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca/src/pages/install/FlashTools.jsx#L1553-L1557). Unverified, and how it is closed is not documented. By CrossPoint's README such a reader does not show up in the browser's list of ports, so the page needs words for that case too. FR-028 is for one that does.

## What a page has to do that the library does not

[`docs/proofs/p7-browser-read.md`](../../docs/proofs/p7-browser-read.md) has it for reading. [`docs/proofs/p8-browser-write.md`](../../docs/proofs/p8-browser-write.md) has it for writing, on the emulated chip.

## Practices of other installers worth keeping

- Read the locks of the chip first, and stop if one is closed or cannot be read.
- Say "Nothing was written" where that is so.
- Always show how to restart by hand.
- Ask for brand and model first: several readers have the same chip.

## What is needed

| Part | There | Missing |
|---|---|---|
| Shared rules for check, install, add, update, restore | yes, and they build for the browser | both slots in one piece of work; the table as it will be; the firmware out of a full package; going on after a cut without the first run's memory; the description of a backup made again |
| Reading in a browser | yes (ISW-11) | a try on a reader |
| Writing in a browser | no | a proof against the emulated chip: write, compare, cut |
| The shared rules in the page | no | a build for WebAssembly with a small interface |
| Brands, models, firmwares | one profile, two rules for versions | data for the picker and for the lists of releases |
| The page | no | picker, table, choices, list and yes, progress, restore |
| Stock firmware | runs, sleeps and wakes in the emulator | its own update, and a reader |
| A place to serve it from | no | the maintainer's choice |

## What the plan decides from this

| Decision | Why, in short |
|---|---|
| [decision-20](../../backlog/decisions/Set-up-both-slots-with-one-list-of-writes.md): one list for both slots | one backup, one yes, and a firmware that starts in between |
| [decision-21](../../backlog/decisions/Let-the-shared-rules-lead-each-step-of-a-piece-of-work.md): the rules lead each step | no check can be missing in the page |
| [decision-22](../../backlog/decisions/Build-the-page-from-plain-files-without-a-framework.md): plain files, no framework | what the browser runs can be read. Tried: the rules with wasm-bindgen 0.2.131 build under the rule against unsafe code, 365 KB |
| [decision-23](../../backlog/decisions/Take-firmwares-as-files-that-the-owner-picks.md): the owner picks files | the maintainer's, with the spec |
