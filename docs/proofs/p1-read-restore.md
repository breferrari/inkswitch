# P1: read the whole flash and restore it

Task ISW-6. Half A, the read, was done on 2026-12-28. Half B, the restore, has not been tried yet, so nothing here shows that a restore works.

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
| Restart | `--after hard-reset` | The USB port came back. What the screen showed is not recorded yet |

The last byte of the flash was read, as 0xFF. esptool 4.4 had refused a read that ends there, on the same reader on 2026-12-27.

**Against the backup of 2026-12-27,** made with esptool 4.4 in pieces: the bootloader, the table, otadata, both app slots, littlefs and coredump are equal. One sector of nvs differs, at 0x9000. The reader was used between the two reads, and nvs is where a running firmware keeps settings.

## Half B: the restore

Not done yet.

## Unverified

- That writing the image back brings this reader back.
- That download mode can be entered on this reader after a write that was cut off.
- Other units, other firmware versions, and other systems than macOS.
