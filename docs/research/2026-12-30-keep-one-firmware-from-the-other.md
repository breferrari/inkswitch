# How to keep one firmware from writing over the other

On 2026-12-30. A note of facts, for ISW-112. Nothing was tried on a reader.

**The problem.** A firmware on this chip writes its own update into the slot that it does not run from. The stock firmware puts a system font there too. With two firmwares on a reader, that slot holds the other one: [seen in the emulator](../proofs/stock-update-in-the-emulator.md).

## In short

| Way | Holds | Needs | State |
|---|---|---|---|
| Slots marked read-only in the partition table | each firmware built with ESP-IDF 5.2 or later that writes through ESP-IDF | one flag for each slot | **seen in the emulator with three firmwares** |
| The chip's own flash regions, set and locked by the loader | by the manual, and only if the lock holds, every firmware | a few registers at each start | **not proven.** Needs an ESP32-S3 to try |
| Single block locks of the flash chip | every firmware that does not send the unlock itself | a setting in the flash chip that a backup does not hold | puts the way back over USB at risk |
| Block protection of the flash chip by halves and quarters | does not fit | | no |
| A tripwire with the debug registers | nothing: it turns a write into a crash | | no |
| A copy of each firmware on the card, and the menu puts the overwritten one back | updates, not fonts | room on the card | built behind a switch: [proof](../proofs/put-back-in-the-emulator.md) |
| Send the writes to the card while they happen | | | no way found |

## Read-only slots

ESP-IDF has a flag `readonly` for a partition. With it on `app0` and `app1`, and nothing else changed, in eink-qemu 0.12.2 with the loader and the menu app of 0e1a105. One run each, with the same touches and keys with and without the flag. After each step the flash was compared with what it was before.

| Firmware that runs | What it was asked | Without the flag | With the flag | What it says then |
|---|---|---|---|---|
| XT Licorice 26102901 | install a system font from the card | 0x10000 to 0x210000 written | nothing in the other slot | "Install failed" |
| XT Licorice 26102901 | update from the card | the other firmware replaced | nothing | "Install failed. The current system was not changed" |
| CrossPoint 2.1.0 | update from the card, in its recovery mode | the other firmware replaced, 0x7B0000 to 0xCC0000 | nothing | "Update failed. Firmware write failed" |
| CrossInk 2.1.0 | the same | 0x7B0000 to 0xAD0000 written when the run ended | nothing | "Update failed. Firmware write failed. ERASE_FAIL" |

CrossPoint's first screen and the boot menu were the same picture with and without the flag.

### One firmware in two versions

After its own update a firmware is in both slots. `install` and `update` leave such slots open. They compare what the images say that they are. The lists for every pair of four real images, with other names given by the owner:

| In the slots | Slots |
|---|---|
| two different ones of CrossPoint 2.1.0, CrossInk 2.1.0 and XT Licorice 26102901, in either order | marked |
| CrossPoint 2.1.0 and a nightly build of it, in either order | open |
| the same image twice | open |

This was one run of a script that is not in the repository, because no image of a firmware is. Run the pairs again when a firmware or a version is added to `profiles/`.

The image of CrossInk 2.1.0 does not hold the text by which CrossPoint is known, although CrossInk is made from CrossPoint.

### Writes that are no update

A search of the source of CrossPoint 2.1.0 (67cd59b) and CrossInk 2.1.0 (1a79aeb), each with its freeink-sdk (f588436), for the calls of ESP-IDF and Arduino that write or erase flash. The only writes into a slot are those of their updates. The others go to `otadata`, to a cache of CrossPoint's in a `spiffs` partition, and to a partition `spiffs` with languages in CrossInk. Read, and not tried. Libraries that a build fetches were not searched.

### A cut while the table is written

The mark is one write of one sector. The same emulator started a flash with two firmwares and with only the first bytes of the marked table, the rest erased. The table has eight entries of 32 bytes, and then its checksum.

| Bytes there | What starts |
|---|---|
| 0, 40, and 272 with half of the checksum | nothing: the loader finds no table that it takes, and restarts for ever |
| 128, before the entry of the menu app | nothing: the loader starts something that restarts at once |
| 160, 224, 256 | the boot menu. It cannot read its record and says that there is nothing to start |
| all | the boot menu with both firmwares |

So no firmware starts after such a cut, and the way out is over USB.

### In both slots, and what comes after a refusal

The same update from the card once more, with each of the three firmwares in slot 1 and in slot 2, and with a control for each: the same touches on the same flash without the flag. The files are CrossPoint 2.1.0 (SHA-256 `e815cb53...`), CrossInk 2.1.0 (`77e76a2d...`) and the app of XT Licorice 26102901 (`ea26cc60...`).

- **Six controls:** each time the firmware wrote into the other slot. CrossPoint had finished and named the new one in `otadata`. CrossInk and Licorice were at 60% when the picture was taken.
- **Six times with the flag:** each says that the update failed, in the words above. Both slots, the table and `otadata` were byte for byte as before.
- **After the refusal,** each was started twice more through the boot menu, put to sleep with its power key, and woken. The same firmware came up each time, the wake did not show the menu, no crash was in the log, and the flash was still the same in all these places.

A first run of this counted for nothing: the touches had missed the file, no update had begun, and so nothing had changed. Since then each case has a control, and its pictures were looked at.

By the sources:

- The flag is there from ESP-IDF 5.2 (commit ab1eb37f), and not in 5.1.6. arduino-esp32 3.0.x has 5.1.4, and 2.x has 4.4.7. `esp_partition_write` and `esp_partition_erase_range` refuse (`components/esp_partition/partition_target.c`, 5.5.5).
- `esp_flash_write` and `esp_flash_erase_region` refuse too, for a range that touches such a partition (`components/spi_flash/esp_flash_api.c` and `spi_flash_os_func_app.c`, 5.5.5).
- The app description of an image has a field for the ESP-IDF version, 32 bytes at 0x90 of the file. Read from the released images: CrossPoint 2.1.0 and CrossInk 2.1.0 say `v5.5.5`, the stock firmware 26102901 says `v6.1-dirty`. In the first two the field for their own version holds that of the Arduino libraries, and the one for ESP-IDF is right all the same. So an installer can tell an image that is too old without a list of names.

What it does not hold:

- a firmware built before 5.2, such as with arduino-esp32 2.x or 3.0.x;
- the flash functions in the chip's ROM, and a firmware that turns ESP-IDF's check off;
- `otadata`: a firmware can still name the other slot for the next start.

And what it costs: a firmware's own update is refused with the rest, over Wi-Fi too. The menu app is built on ESP-IDF, so it is refused as well when it writes a slot. Espressif documents the flag for data partitions. The table tool of 5.5.5 takes it for apps, and nobody promises that later versions will.

## The chip's own flash regions

The ESP32-S3 has four regions for the flash, each with an address, a size in units of 64 KB and its rights. One right is writing through SPI1, the controller that every write and erase of the flash goes through. One lock bit covers them all: ESP32-S3 technical reference manual 1.8, section 15.5; `SYSCON_FLASH_ACE0_ATTR_REG` to `ACE3` and `SYSCON_EXT_MEM_PMS_LOCK_REG` in ESP-IDF's `syscon_reg.h`.

The borders of the slots are 0x10000, 0x7B0000 and 0xF50000, all on 64 KB, and four regions are just enough. So the loader could say "whoever starts now may not write the other slot", whatever that firmware was built with, and change none of them.

An app built with ESP-IDF 5.5 or later sets the first region to the whole flash at its start (`components/esp_system/port/soc/esp32s3/cache_err_int.c`), so all depends on the lock.

Not known, and only a chip can say:

- whether a write and each kind of erase are really refused, and what the firmware sees then;
- what the lock freezes, and which reset opens it. If a firmware's own restart does not, the loader finds the regions of the last start;
- what happens at a wake before the loader runs;
- whether ESP-IDF's own memory protection minds.

In eink-qemu 0.12.2 the registers only keep what is written to them: a region that was shut for reading was read all the same, and the lock did not hold ([the script](../../tests/chip/flash_regions.py)). So the emulator cannot answer this.

It stops updates and fonts alike, as the flag does.

## A table for each firmware

Another way that a project uses ([odroid-go-multi-firmware](https://github.com/ducalex/odroid-go-multi-firmware), `write_partition_table` in `main/main.c`): write another partition table before each switch, so that a firmware does not see the other slot. By the source of ESP-IDF 5.5, `esp_ota_begin` refuses if the only slot is the one that runs. A firmware that writes a slot without it, as CrossPoint and CrossInk do from the card, would meet ESP-IDF's check for the slot that runs, which stops the firmware or gives an error (`components/spi_flash/esp_flash_api.c`, 5.5.5, lines 50 to 62). Not tried. What it asks for:

- a write of the table at each switch, and a cut there leaves none. In the emulator the loader then restarts without end;
- a slot in that table which holds the running firmware, or ESP-IDF stops it (`components/app_update/esp_ota_ops.c`, 5.5.2, line 733);
- the same number of slots for the firmware and for the loader, because `otadata` counts by it.

No project was found that keeps one hosted firmware from writing another one while both are slots in the table that it sees.

## The flash chip

The reader that was read has a flash chip with the ID 0B 40 18. Three parts of XTX have that ID (XT25F128B, XT25F128F, XT25F128F-W), and their status registers differ. From their datasheets:

- **Halves and quarters** can be protected, counted from either end. That fits no slot. The lower half has `nvs` and `otadata` in it, and the upper one the small partition, the record and the menu app, so either would shut something that has to be written.
- **Single blocks** of 64 KB can be locked, until somebody sends the command that unlocks them. That would fit. But the setting that turns this on makes the whole chip locked after each power-on until somebody unlocks it. A start that does not go through our loader, and most of all a restore over USB, might find a chip that takes no write. Whether esptool unlocks it was not read.
- Some bits beside these can be set only once and never undone.
- With its driver for any chip, which this one gets, ESP-IDF gives "done" for a write that the chip ignored, unless the firmware was built to read back what it wrote (`components/spi_flash/spi_flash_chip_generic.c`, 5.5.1). So a firmware would believe that it wrote.

## A tripwire with the debug registers

Read in ESP-IDF 5.5.7 and in a public copy of the Xtensa manual from 2010. Each core has two data breakpoints, which could watch the register that starts a write of the flash. The loader could set one on the first core, and nothing that was read in an app's start clears it. It is no protection all the same:

- the trap goes to the firmware's own handler, which prints an error and restarts. A write becomes a crash, and maybe a loop of them;
- the second core is reset when the firmware starts it, so it is not watched;
- it fires at every command to the flash and does not know the address;
- the firmware can clear it.

The chip can also fix where its handlers lie. Then the loader would own all of them, those included that the firmware needs to run at all. Looked at and set aside.

## Code that the loader puts into memory

Read in ESP-IDF 5.5.7. The loader copies a part of each firmware into memory before it starts it, so in theory it could change the code that writes the flash. Three things are against it:

- there is no one place to change. The compiler put the write to the flash controller into several larger functions, an image has no names for them, and they differ from one firmware to the next;
- there is no place for our own code. Once a firmware runs, all memory is its own;
- a firmware can also call the flash functions in the chip's ROM, which nobody can change.

It would also be a change to a firmware as it runs, which principle I does not allow. On a game console such a hook works because a system lies between the programs and the hardware. Here the firmware is that system.

By the same source, ESP-IDF does not let a firmware write the slot that it runs from: it stops the firmware, or gives an error, unless the firmware was built to allow such writes. So a firmware cannot put an update into its own slot by itself: the menu app or the installer has to.

## The card

- **As a copy.** A checked copy of each firmware lies on the card. A firmware updates itself into the other slot, as it always does. At the next power-on the menu sees it, and writes the overwritten firmware into the slot that is free now. Both are there again, and by the source updates over Wi-Fi would work. A system font stays in the slot for good, so it does not fit.
- **For updates alone.** The owner puts the new file on the card, and the menu writes it into the slot of that same firmware. That works with slots that are shut for the firmwares.
- **In place of the slot, while a firmware writes.** The firmware brings its own code for the flash and for the card, and nothing of inkswitch runs beside it. While the chip writes its flash, code outside the internal memory stands still. And a font is read through the chip's memory map of the flash, which does not reach a card.

## Not verified

- Anything on a reader or on any other ESP32-S3.
- What a firmware does in the days after a refused write. Two starts and one sleep were looked at.
- The update over Wi-Fi with the flag. By the source it uses the functions that refuse.
- The menu app with the flag, when it writes a slot from the card.
- Which of the three flash chips the reader has.
- That a data breakpoint fires at all on a store to the register of a peripheral.
- Whether the ROM's flash functions go through a pointer in memory. None was found.

## Sources

- ESP-IDF, by version and file as named above: <https://github.com/espressif/esp-idf>.
- ESP32-S3 technical reference manual 1.8: pages 696 to 700 and 796 to 800 for the flash regions, page 703 for the place of the handlers.
- Datasheets of XTX, from a distributor's copies and not from the maker: [XT25F128B 1.2](https://datasheet.lcsc.com/datasheet/pdf/8d867a672fb33d557ab1ba9942d04fab.pdf), [XT25F128F 1.2](https://datasheet.lcsc.com/datasheet/pdf/f718263637f283f8976fc94a343bad16.pdf), [XT25F128F-W 1.5](https://datasheet.lcsc.com/datasheet/pdf/4b1f574ab5a8ddf1366e3cf66fef5583.pdf).
- The Xtensa manual: a public copy of an edition from 2010, older than this chip.
