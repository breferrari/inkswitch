# Install, add, update, restore and remove against an emulated chip

2026-12-28, and `update` on 2026-12-29, esptool 5.7.0, eink-qemu 0.12.2. No reader was connected to anything here.

[`tests/emulator/chip.py`](../../tests/emulator/chip.py) starts an emulated ESP32-S3 in download mode, behind a socket on the same computer. The installer's own code runs `backup`, `install`, `add`, `update`, `restore` and `remove` against it, and esptool puts its real stub on the emulated chip.

| Looked at | One firmware, in the second slot | Two, the second starts |
|---|---|---|
| The backup is the flash, byte for byte | yes | yes |
| Without a yes nothing is written | yes | yes |
| After `install` the flash is what the core's list gives, and nvs, littlefs and coredump are as before | yes | yes |
| The flash starts: the menu opens, then the chosen firmware runs | yes | yes |
| The emulator is killed while the menu app is written: the command stops and says what to do | yes | yes |
| The same command goes on, and ends in the same flash | yes | yes |
| The installer itself is killed while the menu app is written: pieces of firmware stay beside the backup, for their owner only. The same command goes on, ends in the same flash, and leaves no pieces | yes | yes |
| `restore` writes nothing without a yes. With it, the flash is the backup, byte for byte | yes, over inkswitch | yes, over inkswitch with the loader and the table filled with 0 |
| The emulator is killed while `restore` writes: it says so, and a second run brings the flash back to the backup | yes | yes |
| `remove` writes nothing without a yes. With it, it makes a backup equal to the flash, and leaves what the core's list gives, with the first loader and table byte for byte | yes | yes, the second stays |
| The emulator is killed while `remove` writes, and the same command goes on to the same flash | yes, inside the loader | yes, inside the copy to the first slot |
| `add` makes a backup equal to the flash, leaves what the core's list gives, and the firmware that was chosen still starts | yes, into the empty slot | yes, over the first |
| The emulator is killed while `add` writes the image, and the same command goes on to the same flash | yes | yes |
| `update` makes a backup equal to the flash, leaves the new build with every other byte as it was, and the reader starts. The same command again finds nothing to do | yes | yes |
| The emulator is killed while `update` writes, and the same command goes on to the same flash | yes, inside the loader | yes, inside the menu app |
| `restore --other-reader`: refused without the option. With it, it makes a backup of the connected reader first, equal to the flash. The emulator is killed while it writes, the same command goes on and makes no second backup, and the flash is the other reader's backup. Then the connected reader's own backup brings it back, byte for byte | yes | yes |

A single `write-flash` of 12 KB, over a flash filled with one value, changed its three sectors and no other byte. `verify-flash` found the same bytes there, and a difference one sector further.

## The guide's commands, with two released firmwares

Task ISW-22, 2026-12-29. The `inkswitch` commands of [the guide](../from-one-firmware-to-two.md) were taken out of the page by a script and run in its order, on an emulated reader as sold, with CrossPoint 2.1.0 for the X4 Pro (`crosspoint-2.1.0-x4pro.bin`) in the first slot and nothing in the second. The names were those that the installer suggests. Loader and menu app were those of commit 7c05496dc0.

| Command | Seen |
|---|---|
| `check` | Names the X4 Pro and both slots, the second one empty |
| `backup` | "The backup is whole" |
| `install` | All five steps. It suggested the name "CrossPoint" |
| `add` with CrossInk 2.1.0 (`firmware-x4-pro-v2.1.0.bin`) | A backup of its own, then both steps. It suggested the name "CrossInk". Both files are in their slots byte for byte |
| `restore` of the first backup | The flash is that backup again, byte for byte |

The script was made for this run and is not in the repository. `restore` ran in a second start of it. The flash was not started here: [released firmwares in the emulator](released-firmware-in-the-emulator.md) has that. The page's build steps were run as written too, on macOS from a fresh clone of commit 7d6066f with ESP-IDF v5.5.5, which has esptool 4.14 with it: both files were there at the end. Not shown: getting the tools, and finding the port.

## Not shown

- **A second reader.** There is one emulated chip, so the address in one backup's description was changed to stand for another one.
- **What another reader's screen values do.** That the flash may say which screen a reader has is read, not seen: [freeink-sdk at 96fae03](https://github.com/Free-Ink/freeink-sdk/blob/96fae03/libs/hardware/XteinkDetect/src/XteinkDetect.cpp#L388) says in a comment that the maker keeps it in nvs, as `screenType` in `hw_calib`, and that a whole flash from another unit overwrites it. The SDK and inkswitch's menu ask the panel itself. CrossInk 2.1.0 keeps the margins of the screen in nvs, as `screen-cal`. Which firmware goes by the maker's value was not looked at.
- **A reset over USB.** A socket has none. Only the first start of esptool resets the chip. Its stub then keeps running, and each later start goes on with it (`--after no-reset-stub`, `--before no-reset`). Here every command that inkswitch uses worked with a stub that was running already. Whether that holds over a reader's USB is open, and `check`, which only reads, shows it first: it fails at its second question if not.
- **The reader's flash chip.** The emulated one is of another maker. The script puts the id of the reader's into esptool's answer, and changes nothing else in it.
- **The shipped loader:** ESP-IDF's stands for it. Outside the guide's run above, the test apps stand for released firmwares too.
- **A cut while the loader or the table is written.** With the stand-in of the Rust tests, `install` refuses a damaged table and prints the way back.
