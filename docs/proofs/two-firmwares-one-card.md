# Two firmwares on one card, in the emulator

Task ISW-55, on 2026-12-29. What CrossPoint 2.1.0 and CrossInk 2.1.0 do to each other's settings was read in their source at those versions, and what matters most was tried with the released files in eink-qemu 0.12.2, on one card. No reader was used, so nothing here is a claim about one (principle VI). What it means for an owner is on [this page](../two-firmwares-one-card.md).

The card had a book of nine pages, a Wi-Fi network and an OPDS server with an invented password. It was read after each step.

## Tried

| Step | Seen |
|---|---|
| CrossPoint, book open, page 4. Then CrossInk | It opens the same book at page 4 |
| CrossInk goes to page 7, reset, CrossPoint | CrossPoint is at page 4 (33 %) |
| CrossInk again | Page 4 too. The file of CrossInk still had page 4: pages 5 to 7 were not saved before the reset |
| CrossPoint saves its settings. CrossInk starts and has none | CrossInk's file has `homeButtonTapAction` 0, which is "Home" in CrossPoint and "Ignore" in CrossInk, and `clockUtcOffsetQ` 48, which is UTC |
| CrossInk, page 6, sleep, reset, CrossInk | Page 6 |
| CrossPoint opens the book. CrossInk after it | "What's New" once more. CrossPoint had written the shared `state.json` without CrossInk's note that it was read |
| CrossPoint saves the OPDS server | `password_obf` is the password, `not-a-secret` |
| CrossInk opens its list of servers | `password_obf` is `CPV1`, four bytes, and the password |
| CrossPoint opens the server | Its password field shows `CPV1`, four signs and `not-a-secret` |
| CrossPoint saves the server with that | The stored bytes are the same as CrossInk's |
| The password is typed again in CrossPoint, `abc` | `password_obf` is `abc` alone. CrossInk shows `abc`, and stores it with its prefix |
| CrossPoint saves the server once more, and CrossInk opens it | CrossPoint shows the prefix and `abc`. CrossInk still shows `abc` |
| CrossInk and then CrossPoint open the Wi-Fi networks | The same. CrossPoint then notes a length of 20 for a password of 12, and takes it as whole |

The stored passwords can be read here because the emulated chip has the number 0. On a reader they are mixed with the chip's own, the same way in both firmwares, so the same is to be expected there. It was not seen.

**Whose change it is.** CrossPoint made these files ([#920](https://github.com/crosspoint-reader/crosspoint-reader/pull/920)), and CrossInk had them from there. CrossInk then put the prefix into `password_obf` ([#177](https://github.com/uxjulia/CrossInk/pull/177)). CrossPoint later added a check for Wi-Fi in fields beside it, and left that one as it was ([#2834](https://github.com/crosspoint-reader/crosspoint-reader/pull/2834)). Reported on 2026-12-29: [CrossInk #1077](https://github.com/uxjulia/CrossInk/issues/1077).

## Read in source, not tried

- **KOReader sync** has the same two forms of a password as the other two ([CrossInk](https://github.com/uxjulia/CrossInk/blob/v2.1.0/lib/Serialization/ObfuscationUtils.cpp), [CrossPoint](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/lib/Serialization/ObfuscationUtils.cpp)).
- **When CrossInk saves a page:** after ten, after five minutes, or on leaving ([source](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/activities/reader/ReaderProgressSaveDebouncer.h)).
- **The folder of a book** has another name in each, so neither sees the other's page after the first time ([CrossInk](https://github.com/uxjulia/CrossInk/blob/v2.1.0/lib/Epub/Epub.cpp), [CrossPoint](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/lib/Epub/Epub.cpp)). An older CrossPoint used a name that CrossInk takes over by renaming the folder. CrossPoint then begins the book again.
- **The clock.** CrossPoint keeps a time zone in a newer setting, `clockTimezone`, that CrossInk does not know. That explains the hour between the two on [the first reader](two-firmwares-on-a-reader.md) if its zone was not UTC.
- **The library:** CrossPoint reads version 2 of the list alone, and CrossInk writes version 10.
- **nvs:** `cphw`, `devid` and `cptime` in both, with the same keys. `crosspoint` and `screen-cal` in CrossInk alone. CrossInk is built without Bluetooth.
- **The data partition:** CrossPoint needs 384 KB there and this one has 80. CrossInk asks for one called `spiffs`, and this one is called `littlefs`.

- **HA Paper 0.3.1:** nvs, and LittleFS in the partitions `userdata` and `www` ([storage](https://github.com/daangeijs/ha-paper/blob/v0.3.1/firmware/src/net/storage.cpp), [its table](https://github.com/daangeijs/ha-paper/blob/v0.3.1/firmware/partitions.csv)). It has no code for the card. Without `userdata` it says "running without files (defaults)" and goes on.

## Not looked at

- Any other version of the three.
- Whether each firmware shows the bookmarks and clippings of the other.
- Plugins, and books in TXT and XTC.
- A connection with any of the passwords.
