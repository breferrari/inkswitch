# The install command against an emulated chip

2026-12-28, esptool 5.7.0, eink-qemu 0.12.2. No reader was connected to anything here.

[`tests/emulator/chip.py`](../../tests/emulator/chip.py) starts an emulated ESP32-S3 in download mode, behind a socket on the same computer. The installer's own code runs `backup` and `install` against it, and esptool puts its real stub on the emulated chip.

| Looked at | One firmware, in the second slot | Two, the second starts |
|---|---|---|
| The backup is the flash, byte for byte | yes | yes |
| Without a yes nothing is written | yes | yes |
| After `install` the flash is what the core's list gives, and nvs, littlefs and coredump are as before | yes | yes |
| The flash starts: the menu opens, then the chosen firmware runs | yes | yes |
| The emulator is killed while the menu app is written: the command stops and says what to do | yes | yes |
| The same command goes on, and ends in the same flash | yes | yes |

A single `write-flash` of 12 KB, over a flash filled with one value, changed its three sectors and no other byte. `verify-flash` found the same bytes there, and a difference one sector further.

## Not shown

- **A reset over USB.** A socket has none. Only the first start of esptool resets the chip, and each later one takes it in download mode as it is. Whether that holds on a reader is open, and `check`, which only reads, shows it first.
- **The reader's flash chip.** The emulated one is of another maker. The script puts the id of the reader's into esptool's answer, and changes nothing else in it.
- **The shipped loader,** and released firmwares: the test apps and ESP-IDF's loader stand for them.
- **A cut while the loader or the table is written.** With the stand-in of the Rust tests, `install` refuses a damaged table and prints the way back.
