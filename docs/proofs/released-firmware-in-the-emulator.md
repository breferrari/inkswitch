# Read a book in a released firmware under inkswitch, in the emulator

2026-12-28, and from the second slot on 2026-12-29, eink-qemu 0.12.2, machine `x4pro`. Tasks ISW-26 and ISW-52. No reader was connected to anything here.

**CrossPoint 2.1.0 for the X4 Pro,** as its project releases it (SHA-256 `e815cb53`...), under inkswitch's loader and table, once in the first slot and once in the second. A test app is in the other one. The state is a made one and no reader's: nvs is empty, there was no update before, and the card holds one book that the script writes. [`released.py`](../../tests/emulator/released.py) does all of it and says where the release is. Nothing of CrossPoint is in this repository.

| Done | Seen |
|---|---|
| Power-on | The boot menu opens. Power starts CrossPoint, which comes up at its home screen |
| Open the book, turn to page 4, sleep with Power, wake with Power. Four times | Each time the loader says "wake", the menu does not open, and the picture is page 4 again, dot for dot. Four such starts, each soon after the last, do not count as crashes |
| Reset while a page is open | The boot menu opens |
| Reset while it sleeps | The boot menu opens |

All of it is the same from both slots. In the flash only nvs changed, which is CrossPoint's own. The loader, the table, otadata, the record, the menu app and both slots stayed as they were.

With a loader that opens the menu at a wake, on purpose, the script fails.

Power was held for a second each time, on the clock of the emulated chip.

From the second slot the script did not reach a page at first. The fault was the script's: it took the menu's last picture, with the second row marked, for CrossPoint's home, and tapped before CrossPoint was there. Now it waits for the start of the firmware and for another picture than the menu's.

## What it cannot show

What is said here of CrossPoint's insides was read in the source of its main branch, and not in that of 2.1.0. None of it was seen in this run.

- **How a reader's Power button behaves:** that a sleep and a wake report the same reasons there, and that "off" is a sleep and does not cut the power. If it does, each power-on opens the menu.
- **How long a wake takes, and how long Power has to be held for it.** In this run inkswitch's loader checked the whole image at each wake. Since ISW-54 it does so only if it did not check it before. CrossPoint may look early in its start whether Power is still down, and then that check asks for a longer press. Whether the loader that is on a reader before the install checks it too is not known. The one in the backup of the first reader was built with ESP-IDF 6.1 and apart from the firmware, and its texts do not say.
- **What loses its power** while a slower loader runs. CrossPoint may be what holds the power rails, from its first lines on. The emulator has none.
- **A restart that CrossPoint may make itself** and want unseen, and **a recovery mode** that may use the second slot. Neither was tried.
- **Its update.**

## A firmware with partitions of its own

On 2026-12-29, HA Paper 0.3.1 (`ed1b4961`) as released, in two flash images: one with its own partition table and no boot menu, one with inkswitch's table and HA Paper in slot 0. `nvs` had the name of a Wi-Fi that is not there, so that HA Paper left its setup screen. Two settings were changed by touch, and the reader was reset.

| Table | Light off, live data: changed to | After the reset | What HA Paper logs |
| --- | --- | --- | --- |
| Its own | 2 min, 60 s | 2 min, 60 s | `userdata` is empty at the first start, and is made ready |
| inkswitch's | 2 min, 60 s | 1 min, 30 s, its defaults | `partition "userdata" could not be found`, and the same for `www` |

Its source (`firmware/src/net/storage.cpp`, `device_services.cpp`) keeps the owner's screens in `userdata` too, and the Wi-Fi and the link to Home Assistant in `nvs`, which is there in both. The Wi-Fi from `nvs` was found again after the reset.

Not tried: a screen saved from the web console, which needs a network, and the console itself, which is in `www`.
