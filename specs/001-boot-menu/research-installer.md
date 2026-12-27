Date: 2026-12-27

# Research: the installer on the computer

Subject: the Xteink X4 Pro (ESP32-S3 rev v0.2, 16 MB flash, native USB-Serial/JTAG, `303A:1001`). Requirement numbers refer to `spec.md`. "As of" means 2026-12-27. Text marked "Inference" is a conclusion from the cited sources, not something a source says. Nothing was run for this note.

## Answer

- The read that fails at the end of flash is a known esptool bug, not a property of the reader. The 4.4 stub picks a 4-byte-address ROM routine one byte too early, and that routine asserts in ROM. It is fixed from 4.5 on. The first check to repeat on the reader is a full read with a current esptool.
- All three libraries can read the whole flash and ask the chip for an MD5. esptool 5.7.0 is the only release found with all the relevant fixes in it, and it is GPL. espflash is MIT or Apache-2.0, but its 4.7.0 release misses fixes that are on its main branch. esptool-js is Apache-2.0 and runs only in Chromium-type browsers. It is what CrossPoint's own web flasher uses.
- A backup can be checked without a second transfer: hash the file, and compare it with the chip's own MD5 of the same range.
- `get-security-info` alone is not enough to tell a locked reader. Four of the relevant fuses need register reads. A USB-locked X4 Pro does not appear as a serial device at all, so for the installer "locked" mostly looks like "not found".
- Without secure boot, an interrupted write leaves flash that does not start but a ROM that still accepts a new write. On the X4 Pro, holding Left through the release of Reset enters download mode. One project reports that as verified on hardware.
- Two emulators run an X4 Pro from a full 16 MB image, with its own bootloader, buttons, and deep-sleep wake. Neither emulates the USB connection that the installer uses.

## 1. Why the last byte is refused

**Cause.** In 4.4 the stub's read loop chooses the 4-byte-address routine when `addr + len > 0x00ffffff`. Here `len` is the length of the whole request, and `addr` moves forward with each block ([stub_commands.c v4.4 L121-L128](https://github.com/espressif/esptool/blob/v4.4/flasher_stub/stub_commands.c#L121-L128)). The stub's MD5 command has the same test ([L160-L167](https://github.com/espressif/esptool/blob/v4.4/flasher_stub/stub_commands.c#L160-L167)). The routine calls `esp_rom_opiflash_wait_idle` and `esp_rom_opiflash_exec_cmd` in ROM ([L16-L52](https://github.com/espressif/esptool/blob/v4.4/flasher_stub/stub_commands.c#L16-L52)).

**It is a known ROM assertion.** An Espressif member wrote that `opi_flash.c 270` appears on the serial line at the failure, from "a failing assertion in the ROM", which is why `--no-stub` fails too ([esptool issue 745](https://github.com/espressif/esptool/issues/745#issuecomment-1285074388)). A collaborator explained the other message: 0x6F is the letter `o`, the start of that text, arriving where a packet was expected ([issue 795](https://github.com/espressif/esptool/issues/795#issuecomment-1313240654)). The same issue then found the off-by-one ([comment](https://github.com/espressif/esptool/issues/795#issuecomment-1321487813)).

**It fits what was seen on the reader.** Inference, from the condition above:

- A read of 0 to 0x1000000 takes the bad path at its first block, whatever the baud rate.
- With 256 KB pieces, only the piece that ends at 0xFFFFFF takes it.
- This does not explain why the other pieces needed retries.

**Fixed after 4.4.** The commit "Correct boundaries for SPIWrite4B and SPIRead4B" changed the read, write, and MD5 tests to `addr + n > 0x01000000` ([21e5914](https://github.com/espressif/esptool/commit/21e59148e73e384947327a0883a753685e03d143)). A collaborator confirmed that it cures reading and writing the last byte of 16 MB ([issue 745](https://github.com/espressif/esptool/issues/745#issuecomment-1363938348)). A comparison of tags shows the commit absent from [v4.4](https://github.com/espressif/esptool/compare/21e59148e73e384947327a0883a753685e03d143...v4.4) and present in [v4.5](https://github.com/espressif/esptool/compare/21e59148e73e384947327a0883a753685e03d143...v4.5). The changelog lists it under 4.5.1 ([CHANGELOG](https://github.com/espressif/esptool/blob/v5.7.0/CHANGELOG.md)).

**What current tools do.** esptool 5.7.0 tries its new stub first and has the old one beside it ([loader.py L178](https://github.com/espressif/esptool/blob/v5.7.0/esptool/loader.py#L178)). The new stub's library uses 4-byte addressing only for chips larger than 16 MB ([flash.c L101-L102](https://github.com/espressif/esp-stub-lib/blob/91e85dc3b84abdaf398773170c237e7056ce0906/src/flash.c#L101-L102), [L142-L155](https://github.com/espressif/esp-stub-lib/blob/91e85dc3b84abdaf398773170c237e7056ce0906/src/flash.c#L142-L155)). So a 16 MB chip never takes that path.

**`--no-stub` in 4.4 had a second limit.** The ROM assumes a 2 MB flash unless it is told the size. A later commit added the flash size to `read_flash` for that reason ([f1eb65f](https://github.com/espressif/esptool/commit/f1eb65f)). A CrossPoint member posted a full X4 Pro read made with `--no-stub` and the newer `read-flash` spelling, 0x000000 to 0x1000000 ([crosspoint-reader issue 3917](https://github.com/crosspoint-reader/crosspoint-reader/issues/3917#issuecomment-6101249462)). The content of that dump was not checked.

**Line 270.** The file name and line are confirmed by the comments above, but not by published source:

- ESP-IDF ships only declarations ([opi_flash.h](https://github.com/espressif/esp-idf/blob/v5.5/components/esp_rom/esp32s3/include/esp32s3/rom/opi_flash.h#L148-L153)) and symbol addresses ([esp32s3.rom.ld L107-L133](https://github.com/espressif/esp-idf/blob/v5.5/components/esp_rom/esp32s3/ld/esp32s3.rom.ld#L107-L133)).
- Espressif states that the ROM code is not open source, and publishes ELF files for it ([esp-rom-elfs](https://github.com/espressif/esp-rom-elfs)).
- Inference: `wait_idle` takes its command format from an initialisation step ([opi_flash.h L249-L254](https://github.com/espressif/esp-idf/blob/v5.5/components/esp_rom/esp32s3/include/esp32s3/rom/opi_flash.h#L249-L254)) that the 4.4 stub did not do. A later commit added it ([b746aa7](https://github.com/espressif/esptool/commit/b746aa7)).

## 2. Which library

As of 2026-12-27:

| | esptool 5.7.0 | espflash 4.7.0 | esptool-js 0.8.0 |
|---|---|---|---|
| Language | Python 3.10 or later | Rust 1.95 or later | TypeScript, in a browser |
| License | GPL-2.0-or-later ([pyproject L13](https://github.com/espressif/esptool/blob/v5.7.0/pyproject.toml#L13)) | MIT or Apache-2.0 ([README L222-L227](https://github.com/esp-rs/espflash/blob/v4.7.0/README.md?plain=1#L222-L227)) | Apache-2.0 ([LICENSE](https://github.com/espressif/esptool-js/blob/v0.8.0/LICENSE)) |
| Released | 2026-11-24 ([releases](https://github.com/espressif/esptool/releases)) | 2026-10-29 ([releases](https://github.com/esp-rs/espflash/releases)) | 2026-12-24 ([releases](https://github.com/espressif/esptool-js/releases)) |
| Full read | yes ([L2500](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L2500-L2574)) | yes ([L1386](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1386-L1462)) | yes ([L1485](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1485)) |
| MD5 made by the chip | yes ([L1609](https://github.com/espressif/esptool/blob/v5.7.0/esptool/loader.py#L1609-L1626)) | yes ([L1244](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1244)) | yes ([L1443](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1443)) |
| Write at any offset | yes ([L1311](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L1311-L1343)) | yes ([L1186-L1216](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1186-L1216)) | yes ([L1946](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1946)) |
| Read fuses | registers, or espefuse | named fields ([L501-L512](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/target/mod.rs#L501-L512)) | registers only ([L439](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L439)) |

### esptool

- It has a documented Python API: connect, run the stub, read, write, verify, reset ([scripting.rst L8-L130](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/esptool/scripting.rst?plain=1#L8-L130)).
- Its license is copyleft. Whether an MIT installer may import it, or should call it as a separate program, is a licensing question for the plan. No source here answers it.
- **Brownout, relevant to a reader on battery.** On an ESP32-S3 rev v0.2 board with 16 MB, the stub in 5.5.0 and 5.6.0 caused a brownout reset while it erased flash, also over native USB. 5.4.0, the old stub, and `--no-stub` worked, and a second board of the same revision did not fail ([esp-flasher-stub issue 124](https://github.com/espressif/esp-flasher-stub/issues/124)). The fix lowers the CPU clock ([esp-stub-lib PR 156](https://github.com/espressif/esp-stub-lib/pull/156)). Its merge commit is the library version in the stub that 5.7.0 ships ([91b6c04](https://github.com/espressif/esptool/commit/91b6c04)).

### espflash

- It works as a library, but the `cli` module has no stability promise ([README L122-L133](https://github.com/esp-rs/espflash/blob/v4.7.0/README.md?plain=1#L122-L133)).
- It has a reset for USB-Serial/JTAG, chosen by the USB product id ([reset.rs L171-L201](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/connection/reset.rs#L171-L201), [L309-L312](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/connection/reset.rs#L309-L312)).
- It can also **burn** fuses, through `Chip::write_efuse` ([target/mod.rs L1867](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/target/mod.rs#L1867)). FR-012 then needs a check that nothing calls it.
- 4.7.0 has the stub version of the brownout report, 1.4.1. The newer stub is only on main ([changelog](https://github.com/esp-rs/espflash/blob/main/CHANGELOG.md), entries 1060 and 1128).
- In 4.7.0, `read-flash --no-stub` returns wrong data after the first 128 bytes ([L1328-L1383](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1328-L1383)). That is fixed on main only ([06c4b0d](https://github.com/esp-rs/espflash/commit/06c4b0d1)). It matters for FR-008 if the installer ever falls back to the ROM loader.
- 4.7.0 empties the output file before it reads ([issue 1179](https://github.com/esp-rs/espflash/issues/1179)). Fixed on main. A backup should go to a new name in any case.

### esptool-js

- It needs Chrome or Edge 89 or later, and has no espefuse equivalent ([README](https://github.com/espressif/esptool-js/blob/v0.8.0/README.md)).
- It depends on esp-flasher-stub `^1.5.0` ([package.json](https://github.com/espressif/esptool-js/blob/v0.8.0/package.json)). Inference from the dates: that version is older than the brownout fix.
- CrossPoint's web flasher, tested by its authors on the X4 Pro, replaces the library's read. In Chrome over USB-Serial/JTAG the 4 KB packets lose bytes, so it asks for 256-byte packets ([flasher.js L651-L679](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L651-L679)). On macOS it also raises the receive buffer to 64 KB ([L608-L614](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L608-L614)).
- It also turns off two watchdogs that the previous firmware may have left running, because they can reset the chip during a transfer ([L630-L649](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L630-L649)).
- It reads in 1 MB pieces, each with its own MD5 and up to three tries ([L962-L991](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L962-L991)). It says a full read takes about 25 minutes ([L955](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L955)). A project that uses esptool for the X4 Pro expects about 3 minutes ([ha-paper](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FIRST_FLASH.md?plain=1#L79)).

### USB-Serial/JTAG by system

- **All:** an app that reconfigures the USB pins, or goes to deep sleep, makes the port disappear ([ESP-IDF, L81-L83](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/usb-serial-jtag-console.rst?plain=1#L81-L83)). "Invalid head of packet" can also come from a bad cable or a brownout ([troubleshooting L207-L217](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/troubleshooting.rst?plain=1#L207-L217)).
- **macOS:** one recent report of no serial data on macOS 27 was a bad USB-C cable ([esptool issue 1213](https://github.com/espressif/esptool/issues/1213)). A compressed write over this port in Chrome stopped at about 75% with an old stub, and a newer stub cured it ([esptool-js issue 255](https://github.com/espressif/esptool-js/issues/255)).
- **Linux:** the user needs the `dialout` or `uucp` group ([troubleshooting L253](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/troubleshooting.rst?plain=1#L253)). An X4 Pro project warns that ModemManager may probe the port ([ha-paper L81](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FLASHING.md?plain=1#L81)).
- **Windows:** esptool 5.2.0 with its old stub had trouble reading flash from an ESP32-S3 rev v0.2 over this port. With the new stub the same read worked in repeated runs ([issue 1155](https://github.com/espressif/esptool/issues/1155)). The old stub is no longer the default in 5.7.0 (section 1). espflash corrected its reset-line workaround in 4.4.0 ([changelog](https://github.com/esp-rs/espflash/blob/v4.7.0/CHANGELOG.md), entry 999).

## 3. Verify a backup without reading twice

**The transfer is already checked.** The stub ends a flash read with an MD5 of the data it sent ([serial-protocol L520-L531](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/serial-protocol.rst?plain=1#L520-L531)), and esptool compares it ([loader.py L1679-L1716](https://github.com/espressif/esptool/blob/v5.7.0/esptool/loader.py#L1679-L1716)). That proves the transfer, not the read from the flash chip.

**An independent check exists.** The command `SPI_FLASH_MD5` (0x13) takes an address and a size, and returns the MD5 of that flash. The ROM returns 32 hex characters, the stub 16 bytes ([L453-L457](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/serial-protocol.rst?plain=1#L453-L457)). The chip reads its flash a second time, but only the digest crosses USB. `verify-flash` works this way: it asks for the digest first, and reads data back only to show differences ([cmds.py L2577-L2699](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L2577-L2699)). CrossPoint's flasher does it for each 1 MB piece ([flasher.js L976-L980](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L976-L980)).

**Limits.**

- In 4.4 it fails at the end of flash for the same reason as a read (section 1).
- It is not available in secure download mode ([L307-L321](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/serial-protocol.rst?plain=1#L307-L321)).
- Inference: one MD5 per piece shows which piece is wrong, and avoids one long wait for 16 MB.
- MD5 finds accidents. It is not a protection against a changed file, so a SHA-256 of the backup kept beside it covers a different case.

**For a restore, the bytes must stay as they are.** esptool can rewrite the flash mode, frequency, and size in a bootloader header while it writes. The default of `write_flash` is `keep` for all three ([cmds.py L1311-L1333](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L1311-L1333)). CrossPoint's full restore passes `keep` explicitly ([flasher.js L1016-L1021](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L1016-L1021)). SC-006 depends on it.

## 4. Tell a locked reader before any write

### The fuses that matter

Names and positions are from the ESP-IDF table ([esp_efuse_table.csv](https://github.com/espressif/esp-idf/blob/v5.5/components/efuse/esp32s3/esp_efuse_table.csv#L137-L180)) and esptool's definitions ([esp32s3.yaml](https://github.com/espressif/esptool/blob/v5.7.0/espefuse/efuse_defs/esp32s3.yaml)). The block starts at 0x60007000, with `DATA1` at +0x34, `DATA2` at +0x38, and `DATA3` at +0x3C ([esp32s3.py](https://github.com/espressif/esptool/blob/v5.7.0/esptool/targets/esp32s3.py)).

| Fuse | Where | If burned | In `get-security-info` |
|---|---|---|---|
| `DIS_DOWNLOAD_MODE` | DATA3 bit 0 | no download mode at all | no |
| `DIS_DIRECT_BOOT` | DATA3 bit 1 | another way to start from flash is off; no effect on USB access (inference) | no |
| `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE` | DATA3 bit 4 | ROM loader does not listen on this USB | no |
| `ENABLE_SECURITY_DOWNLOAD` | DATA3 bit 5 | secure download mode only | yes |
| `DIS_USB_OTG_DOWNLOAD_MODE` | DATA3 bit 31 | ROM loader does not listen on USB-OTG | no |
| `SECURE_BOOT_EN` | DATA2 bit 20 | an unsigned bootloader does not start | yes |
| `DIS_USB_SERIAL_JTAG` | DATA2 bit 23 | the USB device is off | no |
| `SPI_BOOT_CRYPT_CNT` | DATA1 bits 18 to 20 | flash encryption on, with one or three bits set | yes |

The write-protect word `WR_DIS` says which fuses can still be burned. Several share one bit: bit 18 covers download mode, direct boot, USB download, and secure download ([table L20-L60](https://github.com/espressif/esp-idf/blob/v5.5/components/efuse/esp32s3/esp_efuse_table.csv#L20-L60)). Inference: a set `WR_DIS` bit does not lock the reader, but it differs from the known readers and is a reason to report it.

### What the command returns

`GET_SECURITY_INFO` returns flags, the encryption counter, key purposes, and the chip id ([loader.py L1252-L1325](https://github.com/espressif/esptool/blob/v5.7.0/esptool/loader.py#L1252-L1325)). Without espefuse it is `esptool get-security-info` ([cmds.py L2734-L2811](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L2734-L2811)), `security_info` in espflash ([L1260](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1260)), and `getSecurityInfo` in esptool-js ([L834](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L834)). The fuses marked "no" need a register read, which all three libraries offer.

### Secure download mode

It permits sync, flash setup, baud change, plain flash writes, and the security-info command. It permits no flash read, no MD5, and no register read ([serial-protocol L307-L321](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/serial-protocol.rst?plain=1#L307-L321), [troubleshooting L320-L350](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/troubleshooting.rst?plain=1#L320-L350)). So such a reader would accept writes but can give no backup. FR-008 cannot be met there, so FR-010 means refusing it.

### What is known about real X4 Pro readers

- **Unlocked:** one fuse dump shows secure boot, encryption, secure download, and the USB and download-mode locks all off ([x4pro-emu](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/device/efuse-summary.txt#L108-L176)).
- **Locked, one Chinese unit:** exactly three protection fuses were burned: `DIS_USB_SERIAL_JTAG`, `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE`, and `DIS_USB_OTG_DOWNLOAD_MODE`. `DIS_DOWNLOAD_MODE`, secure boot, and encryption were off, no key was burned, and `WR_DIS` was 0 ([report of 2026-10-29](https://github.com/jglerner/XTEink-Lab-X4-Pro/issues/1)). Its author read this from a firmware on the reader, because USB cannot.
- On locked readers no serial port appears, and Left with Reset does not bring one up ([report](https://github.com/crosspoint-reader/crosspoint-reader/issues/4251#issuecomment-6584611017), [a contributor's answer that this is fuse-disabled](https://github.com/crosspoint-reader/crosspoint-reader/issues/4251#issuecomment-6585507146)).

So the installer cannot read the fuses of such a unit. What it can do is explain why no reader was found.

## 5. If a write is interrupted

**What is left in flash.** An erase or write that stops leaves the sector erased or half written.

- At 0x0, the ROM finds no valid bootloader header. Espressif documents the message "Invalid header" for exactly this case, including erased flash ([boot-mode-selection L265-L286](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/boot-mode-selection.rst?plain=1#L265-L286)). During a normal boot the RTC watchdog resets a stalled chip, which then repeats the boot ([startup.rst L45-L47](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/startup.rst?plain=1#L45-L47)).
- At 0x8000, the bootloader starts but cannot use the table, so no app starts. The bootloader reads the table to find the apps ([startup.rst L76](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/startup.rst?plain=1#L76)).

**Why it can be recovered.** The first loader is in mask ROM and cannot be changed ([startup.rst L29](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/startup.rst?plain=1#L29)). It checks the boot pins and can enter download mode before it needs anything from flash ([L41](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/startup.rst?plain=1#L41)). Without secure boot, it does not ask for a signature on the bootloader ([secure-boot-v2 L52](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/security/secure-boot-v2.rst?plain=1#L52)). This holds only while the USB and download-mode fuses are unburned, which is why section 4 comes before the first write.

**How download mode is entered.** GPIO0 low at reset, with GPIO46 low or floating ([boot-mode-selection L61-L86](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/advanced-topics/boot-mode-selection.rst?plain=1#L61-L86)). Over USB-Serial/JTAG the computer can also do it with no button ([ESP-IDF L59](https://github.com/espressif/esp-idf/blob/v5.5/docs/en/api-guides/usb-serial-jtag-console.rst?plain=1#L59)). That worked at the first try on one X4 Pro ([x4pro-emu log L24-L26](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/log.md?plain=1#L24-L26)).

**On the X4 Pro there is a manual way.**

- The Left button is GPIO0, active low, and the boot pin ([freeink-sdk L232-L233](https://github.com/Free-Ink/freeink-sdk/blob/b13e10ce3987c3f7b2ce0aba9027ffc1b7b7f840/docs/xteink-x4pro-support.md?plain=1#L232-L233)). Reset is a small button on the top edge, beside the microSD slot ([ha-paper L91](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FLASHING.md?plain=1#L91)).
- One project reports holding Left while pressing Reset as "verified on hardware", with the ROM's own output, `boot:0x23 (DOWNLOAD(USB/UART0))`. It says to hold Left through the **release** of Reset, because the pin is sampled then ([pocket-x-writer README L158-L179](https://github.com/webmatze/pocket-x-writer/blob/9eac472c37cd4c2007a1aadf4a053f96b7937217/README.md?plain=1#L158-L179)). In its download-mode check it read 32 KB back byte-identical and verified an 8 KB write ([dual-boot.md L121](https://github.com/webmatze/pocket-x-writer/blob/9eac472c37cd4c2007a1aadf4a053f96b7937217/docs/dual-boot.md?plain=1#L121)). Another project describes the same steps and says it has not verified them on its unit ([ha-paper L90-L92](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FLASHING.md?plain=1#L90-L92)).
- To leave: press Reset alone. A reset over USB lands in download mode again ([pocket-x-writer L174-L176](https://github.com/webmatze/pocket-x-writer/blob/9eac472c37cd4c2007a1aadf4a053f96b7937217/README.md?plain=1#L174-L176)). esptool handles a related case with a watchdog reset, but only when the chip is on USB-OTG ([esp32s3.py L347-L371](https://github.com/espressif/esptool/blob/v5.7.0/esptool/targets/esp32s3.py#L347-L371)).
- Consequence for the boot menu: Left cannot be the button held through a reset.

**CrossPoint has a repair for this region.** Its web tools rewrite the bootloader and the partition table over USB, and check the table with the chip's MD5 ([flasher.js L1177-L1184](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L1177-L1184)). Its "bricked" guide is about the ESP32-C3 models and an external programmer ([guide](https://github.com/crosspoint-reader/crosspoint-reader/blob/82bb8a3cb7d0d711afc2a3d360c9c61e00d95171/docs/fix-bricked-xteink.md)).

**What this means for the order.** Inference: large images first and the boot region last keeps the time without a valid bootloader or table to a few small sectors. Until then an interruption leaves the old boot region whole, provided the new images do not overwrite the app it starts.

## 6. Test without a reader

### Espressif's QEMU, machine `esp32s3`

- It starts from the ROM, so it needs a bootloader, a table, and an app in one image. It accepts 2, 4, 8, and 16 MB images ([esp32s3 README L44-L55](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/esp32s3/README.md?plain=1#L44-L55)). Inference: a custom second-stage bootloader and two apps are only bytes in that image.
- Fuses can come from a file, all zero by default ([L154-L172](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/esp32s3/README.md?plain=1#L154-L172)). That allows tests of refusal for each fuse without burning any.
- **esptool can talk to it** over a TCP socket, in download mode (`strap_mode` 0x00), for reads, writes, and fuses. It cannot reset the emulated chip through RTS ([L142-L152](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/esp32s3/README.md?plain=1#L142-L152), [L183-L223](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/esp32s3/README.md?plain=1#L183-L223)). The example there passes 0x04, which the same page calls flash boot, so the value needs a try. Whether espflash accepts a socket was not checked.
- Not emulated: USB, general SPI, I2C, the GPIO matrix, Wi-Fi, Bluetooth, and SD on the S3 ([feature table](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/README.md?plain=1#L10-L45)). The RTC watchdog is missing too ([L239](https://github.com/espressif/esp-toolchain-docs/blob/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu/esp32s3/README.md?plain=1#L239)).
- Deep sleep does not work in it as it is: one project found that `esp_deep_sleep_start()` waits for ever on a bit the model never sets ([x4pro-emu log L42-L43](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/log.md?plain=1#L42-L43)).

### Reader emulators

| | Starts from | Buttons | Deep-sleep wake |
|---|---|---|---|
| [eink-qemu](https://github.com/serialx/eink-qemu/tree/841a6622e5ce070e90ac19a948fce59999be62d4) | full 16 MB dump, or a merged image that keeps its own bootloader and table ([README L148-L154](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/README.md?plain=1#L148-L154)) | GPIO0, 7, and 3 ([keys](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/hw/input/x4pro_keys.c#L1-L5)) | timer, ext0, and ext1, through the ROM with `rst:0x5 (DSLEEP)` ([L665-L669](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/EINK-QEMU.md?plain=1#L665-L669), [L810-L823](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/EINK-QEMU.md?plain=1#L810-L823)) |
| [x4pro-emu](https://github.com/kycube/x4pro-emu/tree/7df1a46360e16ab9b1165f883572020dbf84b7c9) | full 16 MB dump as it is ([README L22](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/README.md?plain=1#L22)) | press, hold, and combinations ([L23-L24](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/README.md?plain=1#L23-L24)) | power button or timer, as a reset with cause 5 ([hardware.md L315-L319](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/hardware.md?plain=1#L315-L319)) |

- Both run unmodified CrossPoint and stock firmware. Both can be scripted without a window ([eink-qemu L320-L335](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/EINK-QEMU.md?plain=1#L320-L335), [x4pro-emu L5-L9](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/README.md?plain=1#L5-L9)).
- When it gets only an app file, eink-qemu adds its **own** bootloader and table. Tests of inkswitch must give it a full image.
- eink-qemu runs a copy of the image, `flash.bin.run`, and changes land there ([README L183-L187](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/README.md?plain=1#L183-L187)).
- eink-qemu models only the serial side of USB-Serial/JTAG ([source L1-L7](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/hw/misc/esp32s3_usb_jtag.c#L1-L7)). Its boot pins are a fixed setting ([gpio L364, L500](https://github.com/serialx/eink-qemu/blob/841a6622e5ce070e90ac19a948fce59999be62d4/hw/gpio/esp32s3_gpio.c#L364)). Inference: holding Left there does not enter download mode, as it would on a reader.
- x4pro-emu does not keep RTC state beyond RTC memory, and its RTC counter restarts at each reset ([hardware.md L315-L319](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/hardware.md?plain=1#L315-L319)). A boot menu that keeps state in RTC registers needs a check on a reader.
- [cross-wasm](https://github.com/jansim/cross-wasm/blob/95775465ee4ff5a585fd802ae3cc093d327ef761/README.md?plain=1#L8-L48) also starts through the ROM and second-stage bootloader, and takes a full 16 MB dump, in a browser.
- [crosspoint-simulator](https://github.com/crosspoint-reader/crosspoint-simulator/blob/841f1db957b4210a9807fb6f4d8fdaef4fd499e5/README.md?plain=1#L3), CrossPoint's own, compiles the firmware for the computer. It has no flash image and no bootloader, so it cannot test the boot menu.

### What still needs a reader

The USB reset into download mode, long reads over real USB, a cable pulled during a write, brownout on battery, Left with Reset, and real sleep power.

## Unverified

- **A full read or MD5 of 16 MB with a current esptool on this X4 Pro.** Sources say it is fixed. No run on this reader is recorded.
- **Why the last-byte read with `--no-stub` failed here.** The Espressif comment says the assertion also occurs without the stub, but the 2 MB limit gives a different error. Which mode produced the `opi_flash.c 270` trace is not recorded.
- **Why the 256 KB pieces needed retries.** No source explains it for esptool on macOS. CrossPoint's note about lost bytes is about Chrome.
- **Which function line 270 is in.** The link to the missing initialisation is an inference. The ROM ELF was not downloaded, so whether it has line information is unknown.
- **Whether every locked X4 Pro has the same three fuses.** The list is from one unit, reported by its owner. Other reports show only the symptom.
- **Left with Reset on this reader.** It is reported as verified by one project, on its own unit.
- **Automatic USB reset while the bootloader is broken.** The sources describe the ROM and the reset separately. No report was found of an X4 Pro recovered from an erased 0x0. The manual way is the fallback to try first.
- **Whether the brownout affects the X4 Pro.** The report is from another board with the same chip revision.
- **Two apps and a custom bootloader in any of the emulators.** It follows from full-image support. No source shows it.

## Sources

- esptool: [v4.4](https://github.com/espressif/esptool/tree/v4.4), [v5.7.0](https://github.com/espressif/esptool/tree/v5.7.0), and issues 745, 795, 1155, 1213
- Espressif stub: [esp-flasher-stub](https://github.com/espressif/esp-flasher-stub), [esp-stub-lib](https://github.com/espressif/esp-stub-lib)
- [ESP-IDF v5.5](https://github.com/espressif/esp-idf/tree/v5.5) and [esp-rom-elfs](https://github.com/espressif/esp-rom-elfs)
- [espflash v4.7.0](https://github.com/esp-rs/espflash/tree/v4.7.0) and its main branch, [esptool-js v0.8.0](https://github.com/espressif/esptool-js/tree/v0.8.0)
- [Espressif QEMU documentation](https://github.com/espressif/esp-toolchain-docs/tree/cdee381dce7b88b5207ec48c72984ca31d495dd3/qemu)
- CrossPoint: [crosspoint-reader](https://github.com/crosspoint-reader/crosspoint-reader), [crosspoint-tools](https://github.com/crosspoint-reader/crosspoint-tools), [crosspoint-simulator](https://github.com/crosspoint-reader/crosspoint-simulator)
- X4 Pro hardware and first-hand reports: [freeink-sdk](https://github.com/Free-Ink/freeink-sdk), [x4pro-emu](https://github.com/kycube/x4pro-emu), [eink-qemu](https://github.com/serialx/eink-qemu), [pocket-x-writer](https://github.com/webmatze/pocket-x-writer), [ha-paper](https://github.com/daangeijs/ha-paper), [the locked-unit fuse report](https://github.com/jglerner/XTEink-Lab-X4-Pro/issues/1)
