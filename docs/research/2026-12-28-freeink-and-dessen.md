# What Free-Ink and dessen would bring to the menu

On 2026-12-28. A note of facts, for a decision that is still to be made. Read in source at these commits:

| Short | What |
|---|---|
| `SDK` | [freeink-sdk, commit 96fae03](https://github.com/Free-Ink/freeink-sdk/tree/96fae03e97cc4cab26de6927b12d3d61acacb62c), MIT |
| `DSN` | [dessen, commit 0a77ec1](https://github.com/Free-Ink/dessen/tree/0a77ec18edd8f07ac2cf5f15196771c6c17b41cf) |
| `CP` | [CrossPoint, pull request 4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559), which added dessen and was merged on 2026-12-25 |

## Where inkswitch stands

- The menu's panel code is a port of freeink-sdk's to C. The commands, their order and their values are the SDK's, and each file says so. The keys, the card and the drawing are inkswitch's own.
- The loader runs before any firmware, in less than 32 KB, and touches neither the panel nor the card (principle VII). Neither project has a part for that stage.
- The menu app had a partition of 253,952 bytes when this was measured. FreeRTOS comes with ESP-IDF, and freeink-sdk uses it too.

## freeink-sdk

**What it covers.** Profiles for many readers, and drivers for their panels, keys, touch, card, battery and light (`SDK` `README.md`, `libs/hardware/BoardConfig`).

**What of it builds without Arduino.** The display, FreeInkUI and the fonts (`SDK` `docs/esp-idf.md`, `CMakeLists.txt`). Keys, touch and card are not in that component. `Wire`, which the touch chip needs, is declared there and not implemented.

**What it costs.** Measured in a throwaway build of the reader's menu at commit 5ab7790, with ESP-IDF v5.5.5. Only the panel code was replaced by the SDK's display. Keys, letters and drawing stayed inkswitch's.

| Menu app | Bytes | Of 253,952 |
|---|---|---|
| As it is | 218,576 | 35,376 left |
| With the SDK's display | 268,560 | 14,608 too many |
| The same, with NVS replaced by empty functions | 258,672 | 4,720 too many |
| That, with shorter texts for faults: silent asserts, no names of error codes, and the SPI interrupt in flash | 235,680 | 18,272 left |
| That, without ESP-IDF's log | 208,128 | 45,824 left |
| That, with writing a firmware back from the card (ISW-17) and a first reading of the touch chip (ISW-49) | 235,936 | 18,016 left |

The SDK's driver for the UC panels keeps readings of a voltage in NVS (`SDK` `libs/display/FreeInkDisplay/src/driver/UcVcom.cpp`). NVS belongs to the hosted firmwares, so the menu would have to leave that out.

## dessen

**What it is.** An interpreter that runs small apps in a sandbox inside a firmware. The firmware gives it the screen, the keys, the card and the network (`DSN` `docs/architecture.md`).

**What it costs.** On an ESP32-C3, by its own numbers: 1,320 bytes for the interpreter, about 9.6 KB with its binding to freeink-sdk. The code that does the work behind each call is not in that. CrossPoint counted about 30.1 KB for all it added (`CP`).

**What an app can do.** Only what is in the list of calls (`DSN` `abi/freeink.api`). None of them restarts the reader, reaches a partition or the raw flash, or chooses a firmware. An app can write and delete files and use the network, and the firmware decides where that leads.

**Where an app can write in CrossPoint.** Anywhere on the card: its paths are taken as they are ([`CrosspointServices.cpp`, commit 82bb8a3](https://github.com/crosspoint-reader/crosspoint-reader/blob/82bb8a3cb7d0d711afc2a3d360c9c61e00d95171/src/activities/plugins/CrosspointServices.cpp#L273-L307)). So an app can also change a copy of a firmware that lies there. A copy on the card is only as trustworthy as everything that can write to the card.

**Its licence.** The repository has no licence file at this commit, and GitHub names none. Only `sdk/rust/Cargo.toml` says MIT. That should be clear before its code is taken into another project.

## The ways to use them

| Way | What it brings | What it needs |
|---|---|---|
| 1. Port what is needed, as now | A small menu app | A port by hand for each new panel, and a look at what the SDK fixed since |
| 2. Use freeink-sdk as a library in the menu app | Its panel drivers and board profiles, kept up by others | A larger partition for the menu, or a build with shorter texts for faults. No NVS. Keys, touch and card without Arduino |
| 3. Run dessen apps in the menu app | Apps without starting a firmware | The services behind the calls. What exists of them is a binding to freeink-sdk, so way 2 or a binding of our own. The menu, which opens when nothing else starts, would then also run code of others. No spec asks for that |
| 4. A small firmware of freeink-sdk and dessen, in a slot of its own | The same apps, started from the menu like any firmware | Somebody who builds it, as a project of its own. No change to inkswitch |
| 5. inkswitch as a dessen app | | Not possible with the calls there are. It also could not open when no firmware starts |

**The size of the partition is easier to change now than later.** It is part of the table that `install` writes, and one reader has that table so far. A change there means a new backup, the owner's yes and the writes of `install` again. More for the menu means less for the two slots, which have 8,126,464 bytes each. CrossInk 2.1.0 for the X4 Pro has 5,870,176.

## Not verified

- The build with the SDK's display was measured and never started, neither in the emulator nor on a reader.
- What the shorter texts cost when a fault has to be found on a reader.
- What keys, touch and card of the SDK would add. They were not built.
- What dessen costs in the menu app on an ESP32-S3.
