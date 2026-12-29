# Bring another build of inkswitch onto a reader, in the emulator

2026-12-29, eink-qemu 0.12.2, esptool 5.7.0. No reader was connected to anything here.

[`update.py`](../../tests/emulator/update.py) makes a flash as sold, puts an earlier build of inkswitch on it, and goes through the core's list of an update. It starts the emulated reader from the flash before, after each write, after cuts at each quarter of the menu app, and with the new loader over the earlier menu app.

| On the reader | Starts as expected, over the build with another version | Over the build of 2026-12-28 |
|---|---|---|
| One firmware alone | 8 of 8 | 8 of 8 |
| Two, the first is chosen | 8 of 8 | 8 of 8 |
| Two, the second is chosen | 8 of 8 | 8 of 8 |
| Two, and none is chosen | 8 of 8 | 8 of 8 |

- **With a whole menu app,** the menu opens and starts the chosen firmware, or waits if none is chosen. That is so for both mixed pairs too: the earlier loader with the new menu app, which a cut between the two writes leaves, and the reverse.
- **After a cut inside the menu app,** the chosen firmware starts without a menu. If none is chosen, the first does.
- **Nothing else changed.** In each of these flashes, every byte outside the loader's place and the menu app's partition was as before: both slots, nvs, otadata, the record, littlefs and coredump.

"The build with another version" is this one, with another letter in the version of each image. The build of 2026-12-28 is the loader and the menu app that a reader had until 2026-12-29.

**Through the real esptool.** [`chip.py`](../../tests/emulator/chip.py) runs the command itself against an emulated chip in download mode:

- Without a cut, the backup it makes is the flash as it was, the reader then has the new build, every other byte is as before, and it starts. The same command again finds nothing to do and makes no backup.
- With the emulator killed inside the loader, and in another case inside the menu app, the command says what to do. The same command goes on, and ends in the same flash.
- 11 of 11 looked-at points were so in each of the two cases, with one firmware and with two.

## Not shown

- **A start after a cut inside the loader.** Nothing may start then. The command goes on from it in download mode.
- **A pair of builds that differ in what they share,** such as the record. There is none yet: ISW-70.
- **The command on a reader.** The same two writes were made there by hand, with esptool: [two firmwares on a reader](two-firmwares-on-a-reader.md).
