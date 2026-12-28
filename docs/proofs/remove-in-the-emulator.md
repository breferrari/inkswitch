# Take inkswitch off again, in the emulator

2026-12-28, eink-qemu 0.12.2. No reader was connected to anything here.

[`remove.py`](../../tests/emulator/remove.py) makes a flash as sold, puts the core's own install on it, and goes through the core's list of a removal. It starts the emulated reader from the flash after each write, and after cuts inside each write: at its beginning and at each quarter, or after 16 bytes for an entry of otadata.

| Chosen before | Stays | Starts as expected |
|---|---|---|
| One firmware alone | it | 18 of 18 |
| The first | the first | 18 of 18 |
| The second | the first | 26 of 26 |
| The first | the second, which moves to the first slot | 39 of 39 |
| The second | the second, which moves to the first slot | 31 of 31 |

Before the shipped table is back, the boot menu opens and starts the firmware that otadata names. After it, that firmware starts without a menu.

**An update after that.** In each case the app that stayed then updated itself with a copy of itself, through ESP-IDF's own calls. It went into the second slot as shipped, and started from there.

## Not shown

- **A cut inside the loader or the table.** Then nothing may start. A second run goes on from it: the Rust tests cut both, and [with the real esptool](install-through-esptool.md) the emulator was killed inside the loader.
- **The shipped loader,** and released firmwares with their own updates: ESP-IDF's loader and the test apps stand for them.
- **A reader.**
