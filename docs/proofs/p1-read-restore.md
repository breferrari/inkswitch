# P1: read the whole flash and restore it

Task ISW-6, done on 2026-12-28. The whole flash was read in one go, written back, and read again: the two reads are equal, and the reader starts.

## What it was run on

| | |
|---|---|
| Reader | Xteink X4 Pro, one unit. ESP32-S3 revision v0.2, 16 MB flash, 8 MB PSRAM |
| Firmware | CrossPoint 2.1.0-dev+2ef913b in app0, the slot in use, and 2.1.0-dev+5666388 in app1 |
| Tool | esptool 5.7.0 with its default stub, on macOS, over the reader's own USB-Serial/JTAG |

## Half A: the read

Nothing was written to the flash. Each command had `--after no-reset`, so that the firmware did not run in between. The next command connected from that state each time, without a button.

| Step | Command | Seen |
|---|---|---|
| Locks | `get-security-info`, and `read-mem` of three fuse registers | No secure boot, no flash encryption, no secure download mode. USB and download mode are open. 0x60007034 = 0x0000d1f5, 0x60007038 = 0, 0x6000703C = 0x00000100, where the one set bit is PIN_POWER_SELECTION and no lock |
| Read | `read-flash 0 0x1000000 first.bin` | 16,777,216 bytes in one go, in 76.0 s, without a retry |
| Check | `verify-flash 0 first.bin` | The digest made by the chip matches the file. The command took 11 s |
| Restart | `--after hard-reset` | The USB port came back. The owner went on to use the reader |

The last byte of the flash was read, as 0xFF. esptool 4.4 had refused a read that ends there, on the same reader on 2026-12-27.

**Against the backup of 2026-12-27,** made with esptool 4.4 in pieces: the bootloader, the table, otadata, both app slots, littlefs and coredump are equal. One sector of nvs differs, at 0x9000. The reader was used between the two reads, and nvs is where a running firmware keeps settings.

## The way back, tried before the write

A write that is cut off can leave a reader that does not start. The way back is the chip's download mode, entered with the buttons: hold Left, press and release Reset, and let go of Left a few seconds later.

| State | `flash-id` with `--before no-reset` |
|---|---|
| The firmware runs | Does not connect, as it must |
| First try with the buttons: the reader restarted as usual | Does not connect |
| Second try, with Left held for longer after Reset was released | Connects |

This was tried with a whole flash. A write that was really cut off was not tried.

After download mode was entered this way, `--after hard-reset` over USB led back into download mode. Reset alone, without Left, started the firmware.

## Half B: the restore

The owner said yes to this write. The image existed twice, and both copies matched their SHA-256.

| Step | Command | Seen |
|---|---|---|
| A difference to undo | `verify-flash 0 first.bin`, after the owner had used the reader | Fails, as it must. One sector differed, 0x9000 in nvs, where the firmware had added an entry |
| Write | `write-flash --flash-mode keep --flash-freq keep --flash-size keep 0 first.bin` | 16,777,216 bytes written in 60.0 s, 72 s for the whole command. esptool's own check of the hash passed |
| Second read | `read-flash 0 0x1000000 second.bin`, before the firmware ran again | 79.7 s. `cmp` finds `first.bin` and `second.bin` equal |
| Start | Reset, without Left | CrossPoint starts |

The owner had also switched the firmware to dark mode before the restore, and it was still dark afterwards. The one entry that was new in the flash is not that setting, so it is not kept there. That it is on the card is likely and was not checked. For the guide: **a restore brings back the flash and not the card**, so a setting that a firmware keeps on the card stays as it is.

## Unverified

- A restore after a write that was really cut off.
- Other units, other firmware versions, and other systems than macOS.
