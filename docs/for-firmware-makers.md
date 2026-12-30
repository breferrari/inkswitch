# If you make a firmware

inkswitch asks for no change in your firmware: no other build, no call, no library. This is what your app meets. What is still open is at the end.

## At a start

- **After a power cycle or a reset from outside,** esptool's included, the boot menu comes first. Your app starts when it is chosen, or after 30 seconds. It then sees a software reset and not a power-on.
- **After a sleep, a restart of your own, a crash or a watchdog,** your app starts again without the boot menu, and sees the reason it would see otherwise. After three crashes in a row, each within 60 seconds of a start, the menu comes first, and again at each wake until the owner chooses.
- **The register `RTC_CNTL_STORE0`** is where the loader counts crashes and notes that it checked your image, as long as nobody else uses it. If your app keeps a value there, the loader leaves it alone, counts nothing, and checks the whole image at each wake. ESP-IDF calls the register reserved. [The plan](../specs/001-boot-menu/plan.md#what-happens-at-a-start) has the two rare exceptions.
- **The loader is a build of its own,** from ESP-IDF v5.5.5. ESP-IDF's app rollback is on in it. It checks the whole image at each start but a wake: there it looks at the header and the segments alone, if it checked the image at an earlier start. [The plan](../specs/001-boot-menu/plan.md#what-happens-at-a-start) has the rules.

## If you want a button for the other firmware

You need none: the owner has the boot menu. If you offer one all the same, build on this.

**What inkswitch promises.** Your app writes an entry in `otadata` that names the other slot, with the state `ESP_OTA_IMG_UNDEFINED`, and restarts itself by software. Then:

- If a whole firmware is in that slot, it starts, and stays the one that a wake starts.
- The boot menu does not call that an update, unless your app wrote the slot too.
- If the slot is empty or damaged, the boot menu opens.

The entry has to be a valid one, as ESP-IDF's format has it: a sequence number above the active one that names the slot, and the checksum over it. Tests in the emulator hold this, from either slot. A sleep or a Reset in place of the restart is not part of it.

**What happens today,** as tried there with a test app, or read in source where it says so:

- **To start the other firmware,** `esp_ota_set_boot_partition()` for the other OTA slot and a restart are enough. ESP-IDF reads and checks the whole image there first, so the call takes a moment, and it fails if the slot is empty or damaged (read in ESP-IDF, not tried). The other firmware sees a software reset. What yours holds in RTC memory or at its pins is still there then (read in ESP-IDF, not tried).
- **It may be on trial then,** as after [an update](#at-an-update). If your app is built with ESP-IDF's rollback, as apps on Arduino usually are ([its library builder](https://github.com/espressif/esp32-arduino-lib-builder/blob/master/configs/defconfig.common) turns it on), the function marks the other firmware as new. If that one does not confirm itself, your app starts again at the next start, a wake included, and the menu says that an update was undone. Arduino confirms an app by itself when it starts, unless the app puts that off. An entry with the state `ESP_OTA_IMG_UNDEFINED` is not on trial, and ESP-IDF's function writes that state only in an app built without the rollback. With the rollback on, write the entry yourself.
- **To the boot menu it is no update.** It marks the firmware that took over as used last, and calls nothing overwritten.
- **For a name on the button,** the other slot's app description is what there is. Many apps carry the name of a library in it. So "the other firmware" is the safe text. Do not read inkswitch's record: its format is its own and may change.
- **The way back** is the boot menu, unless the other firmware has a button of its own.
- **To open the boot menu,** there is no good way. An app that names the `factory` partition makes ESP-IDF erase `otadata`. The menu then opens at each start, wakes included, until the owner chooses, and no firmware starts by itself.

## In the flash

- **Your image,** the app image and not a merged file that begins at 0, is written byte for byte as you release it. It has to fit 7,995,392 bytes, and to be the only thing in its file: `inkswitch add` refuses one with a signature behind it.
- **The slot** can change: an install puts a single firmware from the second slot into the first. An app that asks which partition it runs from gets another answer then.
- **The table** has two more partitions: the boot menu as `factory`, and inkswitch's record. With two firmwares both slots have the flag `readonly`. Each slot is 256 KB smaller, so the second one begins at 0x7B0000. `nvs`, `otadata`, `littlefs` and `coredump` stay where they are.
- **A partition of your own** is not in it. Your app may accept a setting then, and lose it at the next restart, unless it falls back to `nvs` or the card. HA Paper 0.3.1 looks for `userdata` and `www`, and on 2026-12-29 [its settings did not last](proofs/released-firmware-in-the-emulator.md#a-firmware-with-partitions-of-its-own).
- **Both firmwares see the same** `nvs`, `otadata`, `littlefs` and card. Nothing keeps their settings and files apart. A fork may use the same folder on the card as its origin: CrossInk 2.1.0 has its settings and the reading progress in `/.crosspoint`, as CrossPoint has.

## At an update

- **What three firmwares do** at theirs, read in their source, is in [a page of its own](updates.md).
- **With two firmwares, both slots are marked as read-only** in the partition table (`PART_FLAG_READONLY`), because the next OTA slot holds the other firmware. ESP-IDF 5.2 or later refuses the erase and the write then, with `ESP_ERR_NOT_ALLOWED`. Show your owner that the update was refused, and restart as you are. `otadata` can still be written: do not name the other slot after a refused write.
- **To know it before,** read `readonly` of the partition that `esp_ota_get_next_update_partition()` gives. Then you can say that this reader has two firmwares, and that `inkswitch add` brings the new version.
- **With one firmware** there is no mark, and your own update should work as before, through `otadata` and the next OTA slot.
- **Built with an older ESP-IDF,** or past it, your update still goes over the other firmware. The boot menu names that one the next time it opens.
- **An update that you confirm yourself** with `esp_ota_mark_app_valid_cancel_rollback()` is undone if you do not confirm it, as with ESP-IDF's own loader. The boot menu tells the owner once.
- **An install from a computer** with its own bootloader and partition table should remove inkswitch, and may cut off the other firmware.

## Still open

- An update by a released firmware, and an install from a computer over inkswitch.
- What two firmwares do to each other's settings.
- How long the check of the image takes at a start and at a wake on a reader.

CrossPoint 2.1.0 and HA Paper 0.3.1, both as released, came up to their first screens from the two slots of one flash image, in the emulator, with a card in it. That is [this recording](boot-menu.gif). In another run, beside a test app, CrossPoint slept in an open book and woke on the same page, without the menu. [What was seen, and what an emulator cannot show](proofs/released-firmware-in-the-emulator.md).
