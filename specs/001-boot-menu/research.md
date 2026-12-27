Date: 2026-12-27

# Research: boot menu for the Xteink X4 Pro

Builds on two notes and does not repeat them: [the dual-boot note](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) ("note 1") and [its follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md) ("note 2"). Everything here was read from source or documents on 2026-12-27. Nothing was built, flashed or run.

A citation is a short name, a path and line numbers. The short name stands for a base URL. The URL of a citation is the base, the path, and `#L<first>-L<last>`.

| Short | Base URL | Version it holds for |
|---|---|---|
| `IDF` | https://github.com/espressif/esp-idf/blob/v5.5.5/ | ESP-IDF tag v5.5.5 |
| `CP` | https://github.com/crosspoint-reader/crosspoint-reader/blob/82bb8a3cb7d0d711afc2a3d360c9c61e00d95171/ | CrossPoint `develop` as of 2026-12-27 |
| `SDK` | https://github.com/Free-Ink/freeink-sdk/blob/4aee76c9d865acfadceb27cd3d44c725b46d9f57/ | the freeink-sdk commit that `CP` pins as a submodule |
| `SDKM` | https://github.com/Free-Ink/freeink-sdk/blob/cd6703041e713ea641fb70086e8ec64529e3a5c2/ | freeink-sdk `main` as note 1 read it |
| `DSN` | https://github.com/Free-Ink/dessen/blob/ab09b6073d71b532e55215d8204bf746b216355b/ | the dessen commit that `CP` pins as a submodule |
| `UF2` | https://github.com/adafruit/tinyuf2/blob/f3de5bf178fde76732909d9031b089962b60a613/ | tinyuf2 `master` as of 2026-12-27 |
| `LCH` | https://github.com/bmorcelli/Launcher/blob/2a5426843e25e101d4f25240bb4df880b386bc95/ | Launcher `main` as of 2026-12-27 |
| `JAN` | https://github.com/cnf/janus/blob/32453bec1159316553c8e17f5642d43f45e1964e/ | Janus default branch as of 2026-12-27 |
| `OGO` | https://github.com/ducalex/odroid-go-multi-firmware/blob/3a9310f13be7a3d3d8f0d87050077c4801a685af/ | last commit, pushed 2022-10-22 |
| `SDU` | https://github.com/tobozo/M5Stack-SD-Updater/blob/02559369aa29c7727a06640b727805c45ec1fab5/ | last commit, pushed 2025-09-09 |

Lines marked "Inference" are conclusions drawn here from the cited code. They are not statements of a source and were not tested.

## Answer

What the facts point to, as facts and trade-offs. Nothing here is a decision.

1. **Who decides at each start.** Only the second-stage bootloader can pick the app, and the stock one cannot be told to read a button on a wake from deep sleep: its two GPIO options are skipped when the reset reason is deep sleep (`IDF` `components/bootloader/subproject/main/bootloader_start.c` L90). A boot menu that works on a wake therefore needs a replaced bootloader with its own selection code. ESP-IDF supports that by overriding the bootloader's `main` component (question 1). One project already does it for unmodified guests on another board (`JAN`, question 8).
2. **Where the screen is drawn.** The bootloader on an ESP32-S3 with the table at 0x8000 has 32 KB of flash and runs from about 60 KB of RAM with no drivers (question 1). The open X4 Pro panel drivers are three Arduino C++ files of 43 to 73 KB of source each, one per controller (question 5). The facts favour a bootloader that only reads a button and a small record, and a menu app in a partition of its own that does the drawing. That app can be of subtype `factory` or `test`: no hosted firmware's update can target either (question 3).
3. **Updates are the hard part.** An unmodified app reads the one table at 0x8000 and writes "the next OTA slot" in it. No static table keeps two firmwares apart: with two OTA slots the next slot is the other firmware, with three it is the other firmware for one of the two, and with one slot CrossPoint's card update would erase the slot it runs from (question 3). The one technique that fits is a table rewritten per firmware, so each sees its own slot and a spare. A published project rewrites the table at each selection (`OGO`), but none documents surviving a hosted firmware's own OTA (question 8).
4. **The flash is too small to do that comfortably.** Own slot plus spare for two firmwares means three app slots. Three equal slots in the room of the stock two are 0x540000 (5,505,024 bytes) each, with no room for a menu app. CrossPoint 2.1.0 for the X4 Pro is 5,360,960 bytes and 1.6.5 was 5,632,640 (question 4). The alternative, two large slots, a menu app, and a small second OTA slot that no image fits, makes a hosted firmware's own update fail without damage instead of succeeding (question 3, inference).
5. **Buttons and wake.** The X4 Pro has three GPIO buttons: Left GPIO0 (a boot strap), Right GPIO7, Power GPIO3 (the deep-sleep wake pin). CrossPoint already uses Right + Power at start for its own recovery screen (question 5). No unmodified firmware can ask for the boot menu: a dessen app cannot restart the reader or write flash, NVS or RTC memory, only files on the card (question 7).

## 1. Customising the second-stage bootloader (ESP-IDF v5.5)

**Hooks.** Two weak functions, `bootloader_before_init` and `bootloader_after_init` (`IDF` `components/bootloader/subproject/main/bootloader_hooks.h` L26-36). The stock entry point calls the first before hardware init and the second right after it, both before the partition is selected (`IDF` `components/bootloader/subproject/main/bootloader_start.c` L26-41). They return nothing, so a hook cannot change the stock selection by its return value. Hooks live in a component under the project's `bootloader_components` directory, and need an extra symbol so the linker keeps them (`IDF` `examples/custom_bootloader/bootloader_hooks/README.md` L38, L55-60).

**Full override.** A component named `main` under `bootloader_components` replaces the whole second-stage bootloader code (`IDF` `examples/custom_bootloader/bootloader_override/README.md` L51-52). `select_partition_number` and `selected_boot_partition` are `static` in the stock file (`IDF` `bootloader_start.c` L18-19), so they cannot be replaced one by one: the override carries its own copy of `bootloader_start.c`. The stock file marks the place: "Customer implementation. if (gpio_pin_1 == true && ...){ boot_index = required_boot_partition; }" (`IDF` `bootloader_start.c` L131-134). The override README warns that code called while the image is being loaded has to sit in `iram_loader_seg` (`IDF` `examples/custom_bootloader/bootloader_override/README.md` L10).

**Espressif's own multi-boot example.** `examples/custom_bootloader/bootloader_multiboot` overrides the bootloader "so that it can load any IDF-based project", lists the app partitions, and lets the user pick one over the serial console (`IDF` `examples/custom_bootloader/bootloader_multiboot/README.md` L8-10, L26-38). It reads the keys with a ROM UART call and boots with `bootloader_utility_load_boot_image(&bs, partitions[select].number)` (`IDF` `examples/custom_bootloader/bootloader_multiboot/bootloader_components/main/bootloader_start.c` L47, L127). Its menu is serial text, not a display.

**What bootloader code can use.** "In the bootloader space, you cannot use the drivers and functions from other components unless they explicitly support run in bootloader." (`IDF` `docs/en/api-guides/bootloader.rst` L190). The bootloader build links only `esp_hw_support`, `esp_system`, `hal`, `soc`, `bootloader_support`, `log`, `spi_flash`, `efuse`, `newlib` and a few others (`IDF` `components/bootloader/subproject/CMakeLists.txt` L19-36). From there:

- **GPIO: yes.** The stock check does it with `esp_rom_gpio_pad_select_gpio`, `gpio_ll_input_enable`, `esp_rom_gpio_pad_pullup_only` and `gpio_ll_get_level` (`IDF` `components/bootloader_support/src/bootloader_common.c` L37-54).
- **Flash and otadata, read and write: yes.** The stock bootloader erases and writes otadata sectors itself (`IDF` `components/bootloader_support/src/bootloader_utility.c` L310-320, L398-404, L447-451) and reads the table and otadata through `bootloader_mmap` (L106-114, L151).
- **Reset reason: yes**, `esp_rom_get_reset_reason(0)` (`IDF` `bootloader_start.c` L90).
- **RTC memory: yes, with a condition.** A reserved block of RTC FAST memory holds a partition position and a reboot counter (`IDF` `components/bootloader_support/src/bootloader_common_loader.c` L234-262). A custom area in it "is available for both the bootloader and the application. (The application and bootloader must be compiled with the same option)" (`IDF` `components/bootloader/Kconfig.projbuild` L390-400). An unmodified hosted app was not compiled for inkswitch, so nothing guarantees it leaves that area alone (see "Unverified").
- **NVS, read only:** `storage/nvs/nvs_bootloader` is listed as a component that can be used in the bootloader (`IDF` `docs/en/api-guides/bootloader.rst` L190-192).
- **ADC: no driver.** The `hal` and `soc` register layers are linked, the ADC driver is not (`IDF` `components/bootloader/subproject/CMakeLists.txt` L19-36). tinyuf2 reads an ADC from its custom bootloader on one board (`UF2` `ports/espressif/bootloader_components/main/double_reset_adc.c`, named in `UF2` `ports/espressif/README.md` L60). The X4 Pro does not need one (question 5).
- **SPI for a display: no driver.** Same rule. It would be register-level or bit-banged code written for the bootloader. No project was found that draws on a display from an ESP-IDF second-stage bootloader (tinyuf2 lights an LED there and draws from its app; `UF2` `ports/espressif/README.md` L3, L56).

**Size limit.** The bootloader is at 0x0 on the ESP32-S3 (`IDF` `components/bootloader/Kconfig.projbuild` L7-12). Its size is the table offset minus that: `#define ESP_BOOTLOADER_SIZE (ESP_PARTITION_TABLE_OFFSET - ESP_BOOTLOADER_OFFSET)` (`IDF` `components/bootloader_support/include/esp_flash_partitions.h` L58-61). With the table at 0x8000 that is 0x8000 bytes, 32 KB. A larger binary fails the build with "Bootloader binary size [..] is too large for partition table offset", and the documented ways out are a lower log level, size optimisation, or a higher table offset (`IDF` `docs/en/api-guides/bootloader.rst` L157-165). The table offset cannot be raised here, because hosted apps read the table at 0x8000 (question 3). In RAM the default S3 bootloader segments are 0x3000 + 0x7000 of code and 0x5000 (20,480 bytes) of data (`IDF` `components/bootloader/subproject/main/ld/esp32s3/bootloader.ld` L27-31). The stock X4 Pro bootloader is 18,736 bytes (note 1, part 7c).

**Is drawing on the panel from the bootloader realistic?** Primary sources do not answer this directly. The facts:

- 32 KB of flash in total, about 14 KB above the size of the stock bootloader (above).
- An 800 x 480 one-bit frame is 48,000 bytes, more than the 20,480-byte data segment, so a frame buffer does not fit and rows would have to be streamed (arithmetic; panel size from `SDK` `libs/hardware/BoardConfig/include/BoardConfig.h` L2156-2157).
- The panel controller differs per batch: SSD1677, UC8179 or UC8279 (question 5). Each needs its own init and refresh sequence.
- No SPI driver and no font code exist in bootloader space (above).
- On a wake from deep sleep the pads are still held: "For Deep-sleep wakeup, this is already being handled at the application startup stage" (`IDF` `docs/en/api-reference/system/sleep_modes.rst` L272), which a bootloader would have to do itself before driving display pins.

Inference: possible in principle, against every one of these limits at once. A menu app in its own partition has none of them, at the price of one more image load when the button is held.

**`factory` and `test` partitions, and how the stock bootloader picks them.**

- `factory` (subtype 0x00) "is the default app partition. The bootloader will execute the factory app unless there it sees a partition of type data/ota, in which case it reads this partition to determine which OTA image to boot." and "OTA never updates the factory partition." (`IDF` `docs/en/api-guides/partition-tables.rst` L134-136). In code: with no otadata partition the index is `FACTORY_INDEX`; with both otadata entries empty or invalid and a factory partition present, "Defaulting to factory image" (`IDF` `components/bootloader_support/src/bootloader_utility.c` L379-415). If otadata is invalid in another way, it also falls back to factory (L460-462).
- `test` (subtype 0x20) "is a reserved subtype for factory test procedures. It will be used as the fallback boot partition if no other valid app partition is found. It is also possible to configure the bootloader to read a GPIO input during each boot, and boot this partition if the GPIO is held low" (`IDF` `docs/en/api-guides/partition-tables.rst` L140). In code the fallback is the last step of `bootloader_utility_load_boot_image` (`IDF` `bootloader_utility.c` L622-625).
- Load order when the selected image does not load: down from the selected index to factory, then up through the remaining OTA slots, then test, then reset (`IDF` `bootloader_utility.c` L594-629).
- `CONFIG_BOOTLOADER_FACTORY_RESET`: "GPIO triggers factory reset", default off (`IDF` `components/bootloader/Kconfig.projbuild` L148-150). When the pin is held for the hold time, the bootloader erases the data partitions named in `CONFIG_BOOTLOADER_DATA_FACTORY_RESET` (default "nvs") and, with `CONFIG_BOOTLOADER_OTA_DATA_ERASE`, the otadata, then selects again (`IDF` `bootloader_start.c` L92-112; `Kconfig.projbuild` L194-204; `docs/en/api-guides/bootloader.rst` L71-91). With otadata erased, that selection is factory, or `ota_0` when the table has no factory (`bootloader.rst` L81).
- `CONFIG_BOOTLOADER_APP_TEST`: "GPIO triggers boot from test app partition", default off, "A boot from "test" partition will occur if there is a GPIO input pulled low while device starts up." (`IDF` `Kconfig.projbuild` L213-220). When the pin is held, the index becomes `TEST_APP_INDEX` if the table has a test partition, else the boot fails (`IDF` `bootloader_start.c` L115-129). "Once the GPIO input is released and the device has been rebooted, the default boot sequence will be enabled again" (`IDF` `docs/en/api-guides/bootloader.rst` L119). The pin gets its internal pull-up (L117).
- `CONFIG_BOOTLOADER_HOLD_TIME_GPIO`: whole seconds, default 5 (`IDF` `Kconfig.projbuild` L259-265). The check returns at once when the pin is not at the level on the first sample, and otherwise polls until the time has passed (`IDF` `bootloader_common.c` L44-53). Inference from L52: a value of 0 makes it a single sample.
- **Both GPIO options are skipped on a wake from deep sleep**: they sit inside `if (esp_rom_get_reset_reason(0) != RESET_REASON_CORE_DEEP_SLEEP)` (`IDF` `bootloader_start.c` L90). On the X4 Pro a start by the power button is normally such a wake (question 6). So the stock options, even in a self-built stock bootloader, do not open a boot menu on a normal start.

## 2. Does an unmodified Arduino-ESP32 app boot under another bootloader and table?

Primary sources say what the bootloader checks and what the app reads. They do not test CrossPoint under a self-built bootloader; that is in the spec's open questions.

**What the bootloader checks before it starts an image.**

- Image magic and segment count (`IDF` `components/bootloader_support/src/esp_image_format.c` L396-408).
- Chip id in the image header against the bootloader's own target (`IDF` `components/bootloader_support/src/bootloader_common_loader.c` L120-126).
- Minimum and maximum chip revision in the image header against the eFuse revision (L38-66, L129-133).
- On targets other than the ESP32, the eFuse block revision range in the app description (`IDF` `esp_image_format.c` L796-806).
- Checksum and SHA-256, unless validation is skipped on a deep-sleep wake (question 6).
- These are properties of the image and the chip, not of which bootloader build runs them. The same images already pass them under the stock bootloader (note 1, part 1c).

**Where the app may sit.** "Partitions of type app have to be placed at offsets aligned to 0x10000 (64 KB)." (`IDF` `docs/en/api-guides/partition-tables.rst` L220). An app finds the slot it runs from at run time, from the flash address its own code is mapped from (`IDF` `components/app_update/esp_ota_ops.c` L700-734). Janus states the consequence for guests: "ESP-IDF apps read the partition table from flash at runtime and aren't tied to a flash address" (`JAN` `README.md` L117-118). One counter-example is on record: the stock 7.6.8 image was linked for its slot and "is not relocatable" (note 1, part 7c). CrossPoint is installed into either stock slot by its own flasher (note 1, part 1c).

**Flash mode, frequency and size.** They come from the app's header, not the bootloader's: the bootloader "will reconfigure the flash using values read from the currently selected app binary's header (and NOT from the second-stage bootloader header)" (`IDF` `docs/en/api-guides/bootloader.rst` L51-53). CrossPoint builds with `flash_mode = dio`, 16 MB (`CP` `platformio.ini` L145; note 1, part 1a).

**Bootloader and app versions.** "the bootloader supports booting apps built from newer versions of ESP-IDF" and "The bootloader does not support booting apps from older versions of ESP-IDF." (`IDF` `docs/en/api-guides/bootloader.rst` L22-24). CrossPoint is built on ESP-IDF v5.5.5 (note 2, part 1). A bootloader built from v5.5.x is therefore not newer than CrossPoint and is older than a stock Licorice image built on v6.1 (note 1, part 7a), the supported direction for both. Janus builds its bootloader with the oldest ESP-IDF among its guests for this reason (`JAN` `README.md` L26-28). Observed against the documented rule: the stock bootloader is ESP-IDF v6.0.1 and starts CrossPoint, an older-IDF app (note 1, parts 1b and 1c).

**The partition table.** The app reads it from flash at the offset compiled into it (`IDF` `components/bootloader_support/include/esp_flash_partitions.h` L58-59), default 0x8000 (`IDF` `components/partition_table/Kconfig.projbuild` L153-157). It needs every partition it looks up by type, subtype or label to exist: for CrossPoint at least `nvs`, `otadata` (found by type, `CP` `src/network/OtaBootSwitch.cpp` L17-18) and an app partition that contains its running code. Janus lists the same condition (`JAN` `README.md` L119-122). Which labels CrossPoint looks up for its file system and core dump was not read (see "Unverified").

**Rollback flags.** Rollback is compiled twice, into the bootloader and into the app. App side: `esp_ota_set_boot_partition` writes state `NEW` when the app has rollback on (`IDF` `docs/en/api-reference/system/ota.rst` L141-142), and the Arduino core marks itself valid only when it finds `PENDING_VERIFY` (note 2, part 1). Bootloader side: only a rollback-enabled bootloader turns `NEW` into `PENDING_VERIFY` and `PENDING_VERIFY` into `ABORTED` (`IDF` `bootloader_utility.c` L396-405, L446-452). Without rollback in the bootloader, an entry is valid unless its state is `INVALID` or `ABORTED` (`IDF` `bootloader_common_loader.c` L74-82), and "ESP_OTA_IMG_NEW and ESP_OTA_IMG_PENDING_VERIFY states are not used" (`IDF` `ota.rst` L94). Inference: a hosted app with rollback on runs under a bootloader with or without it. With it, the app has one boot to confirm itself, as today.

**RTC memory.** See question 1: a custom RTC area needs the same option in both builds (`IDF` `Kconfig.projbuild` L395-400). CrossPoint keeps its own values in RTC memory across restarts (`CP` `src/main.cpp` L161-164; `CP` `lib/hal/HalSystem.cpp` L26-30).

**What must match, in short.** Chip id and revision range; an app offset on a 64 KB boundary; a table at 0x8000 with every partition the app looks up, and a slot that holds its image; a bootloader built from an ESP-IDF not newer than the app's; no secure boot or flash encryption introduced. What need not match: the bootloader's own flash header settings, and its rollback option.

## 3. How the OTA functions choose slots, and a layout where A's update cannot overwrite B

**`esp_ota_get_next_update_partition`** (`IDF` `components/app_update/esp_ota_ops.c` L737-783):

- It walks the subtypes `ota_0` to `ota_15` in order and returns the first OTA partition after the one it starts from. If the start is the last OTA slot, or is not an OTA partition at all (factory, test), it returns the first OTA partition in the table (L750-781).
- It never returns a factory or test partition.
- With exactly one OTA slot, and the app running from it, it returns that same slot (L766-781: `default_ota` is the only candidate). The header says "The result of this function is never the same as this argument" (`IDF` `components/app_update/include/esp_ota_ops.h` L290-292); the code does not hold that for one slot.
- `esp_ota_begin` refuses a non-OTA app partition, and refuses the running partition with `ESP_ERR_OTA_PARTITION_CONFLICT` (`IDF` `esp_ota_ops.c` L153-162).

**`esp_ota_set_boot_partition`** (`IDF` `esp_ota_ops.c` L599-640): it verifies the image, then for a factory target erases the whole otadata partition (L609-617), and for an OTA target writes a new sequence number into the otadata sector that is not the active one (L552-597). The slot is `(ota_seq - 1) % number of OTA slots`, in the app (L689) and in the bootloader (`IDF` `bootloader_utility.c` L443-444). The number of slots is counted from `ota_0` upward until a subtype is missing (`IDF` `esp_ota_ops.c` L542-550). The bootloader counts every OTA entry it sees (`IDF` `bootloader_utility.c` L193-197). Inference: a table with a gap in its OTA subtypes makes the two counts differ.

**CrossPoint does not use `esp_ota_set_boot_partition`.** It writes otadata itself, and picks the sequence number "assuming 2 OTA partitions" with `% 2` (`CP` `src/network/OtaBootSwitch.cpp` L57-60). Inference: under a table with three or more OTA slots, the number it writes can select a slot other than the one it just wrote.

**Consequences per layout.** `A` and `B` are the two firmwares.

| Table the app sees | A's update writes | Result |
|---|---|---|
| `ota_0` = A, `ota_1` = B (today) | the other slot | B is erased (note 1, part 4) |
| `ota_0`, `ota_1`, `ota_2` with A, B and one spare | the next subtype | Whichever firmware sits just before the other erases it. Round-robin goes by subtype, not by which slot is free (`IDF` `esp_ota_ops.c` L758-779). CrossPoint's `% 2` is also wrong there |
| boot menu as `factory` or `test`, plus `ota_0` = A, `ota_1` = B | the other slot | B is erased. The boot menu is safe: the function never returns factory or test |
| only `ota_0` = A visible | the slot it runs from | Wi-Fi OTA stops with an error at `esp_ota_begin` (`CP` `src/network/OtaUpdater.cpp` L114-125; `IDF` `esp_ota_ops.c` L159-162). CrossPoint's card update erases and writes the partition directly (`CP` `src/network/FirmwareFlasher.cpp` L285, L324-349) and no check against the running slot was seen in that function (L281-360). Inference: it would erase the firmware while it runs |
| `ota_0` = A, `ota_1` = spare, B not listed | the spare | B is untouched: an app reaches flash through the partitions in its table. A then runs from the spare, and its old slot is the new spare |
| `ota_0` = A, `ota_1` = a slot too small for any image, B not listed | the small slot | Inference: the card update refuses with `TOO_LARGE` before erasing (`CP` `FirmwareFlasher.cpp` L118-135, L285-300); the Wi-Fi OTA erases the small slot and fails while writing. Nothing of A or B is lost, and nothing is updated |

**So a layout that protects B needs a different table for each firmware.** No static table does it (rows 1 to 4).

**Can the bootloader present different views?** No. The app does not ask the bootloader for the table. It reads flash at `CONFIG_PARTITION_TABLE_OFFSET`, a constant compiled into the app (`IDF` `esp_flash_partitions.h` L58-59), default 0x8000 (`IDF` `components/partition_table/Kconfig.projbuild` L153-157). The offset could differ per app only if each app were rebuilt with another value, which "unmodified" rules out. Both hosted firmwares therefore read the sector at 0x8000. A different view means different bytes in that sector at the time the app runs. The table carries an MD5 that is checked (`IDF` `docs/en/api-guides/partition-tables.rst` L11, L295-298; `IDF` `components/bootloader_support/src/flash_partitions.c` L16-43), so a rewritten table has to carry a correct one.

**Is there a published technique for two independent OTA-updating firmwares on one ESP32?** None was found that documents it.

- odroid-go-multi-firmware rewrites the table at each selection: "When you select an application to boot, the ESP32's partition table is rewritten to make it seem like the app is the only thing there. That way any existing, unmodified, Odroid-GO applications will work." (`OGO` `README.md` L80-82). It says nothing about an app's own OTA.
- Launcher rewrites the table when it installs or resizes apps (`LCH` `README.md` L67, L75-82, L230-231).
- Janus keeps one static table and ignores otadata (`JAN` `README.md` L87-96). Its README does not say what happens when a guest updates itself into the next OTA slot, which is the other guest's.
- Every X4 Pro project in note 1 either blocks the reader's update or reinstalls the other firmware afterwards.
- No bootloader that swaps table sectors was found.

**"The boot menu rewrites the table sector on each switch": the trade-offs.**

- *Power loss.* The table is one 4 KB sector with no second copy that the stock bootloader or an app would read. ESP-IDF classes its own partition-table update as "Unsafe update mode": "a power interruption during the update can cause issues that prevent the current application from loading, potentially leading to an unrecoverable state" (`IDF` `docs/en/api-reference/system/ota.rst` L17-20). otadata, by contrast, is two sectors "to prevent problems if there is a power failure while it is being written" (L34). Inference: a replaced bootloader can keep its own record elsewhere and write the sector at 0x8000 again before it loads an app, since it can write flash (question 1). That moves the single point of failure from the table to the bootloader's own record, which can be two sectors like otadata.
- *Flash wear.* One sector erase per switch for the table, and one more for otadata if the boot menu also sets it. A switch is a deliberate user action, not something that happens at every start. Primary sources do not give the erase endurance of the X4 Pro's flash chip (see "Unverified").
- *What the hosted app does behind the boot menu's back.* After its own update the app has moved to the spare and changed otadata. The boot menu has to notice at the next start, from otadata and the image headers, and treat the old slot as the new spare. Inference from the mechanism above; untested.
- *A firmware installed from a computer with its project's tools* replaces the bootloader and the table (note 2, part 2). No table scheme survives that; it can only be detected afterwards from a computer.
- *Shared data.* Both views list the same `nvs` unless the tables differ there too. Janus names the cost: "Two guests that use the same NVS namespace and keys will see each other's settings." (`JAN` `README.md` L144-145).

## 4. The 16 MB budget

**Fixed points of the stock layout** (note 1, part 1b): bootloader region 0x0 to 0x8000, table 0x8000, `nvs` 0x9000, `otadata` 0xE000, apps 0x10000 to 0xFD0000 (0xFC0000 = 16,515,072 bytes), then 0x14000 + 0x1C000 = 0x30000 (196,608 bytes) of file system and core dump to the end. Nothing is unallocated.

**Image sizes, CrossPoint for the X4 Pro**, from the release asset listings on GitHub (sizes only, nothing downloaded), as of 2026-12-27:

| Release | Published | Bytes |
|---|---|---|
| 1.6.0rc | 2026-08-17 | 5,335,456 |
| 1.6.0 | 2026-09-05 | 5,341,040 |
| 1.6.5rc | 2026-09-14 | 5,618,256 |
| 1.6.5 | 2026-09-27 | 5,632,640 |
| 2.0.0rc | 2026-10-19 | 5,354,416 |
| 2.0.0 | 2026-11-01 | 5,377,104 |
| 2.1.0rc06 | 2026-11-25 | 5,357,328 |
| 2.1.0 | 2026-12-15 | 5,360,960 |
| nightly of 2026-12-27 | | 5,288,400 (note 2, part 8) |

Source: https://api.github.com/repos/crosspoint-reader/crosspoint-reader/releases (asset names matching `x4pro`). So 5.29 to 5.63 MB over four months, not monotonic. Other X4 Pro images run from 5.36 MB to 6.79 MB (note 1, part 1d); the stock and Licorice images are 5.5 to 6.8 MB.

**What fits where** (arithmetic; app offsets and sizes on 64 KB boundaries, `IDF` `docs/en/api-guides/partition-tables.rst` L220):

| Layout between 0x10000 and 0xFD0000 | Slot size | Holds |
|---|---|---|
| two slots (stock) | 0x7E0000 = 8,257,536 | every image listed |
| menu app 0x40000 + two slots | 0x7C0000 = 8,126,464 | every image listed |
| three slots, no menu app | 0x540000 = 5,505,024 | CrossPoint 2.1.0 with 144,064 bytes to spare; not 1.6.5 (127,616 over), not stock or Licorice |
| menu app 0x30000 + three slots | 0x530000 = 5,439,488 | CrossPoint 2.1.0 with 78,528 bytes to spare; not 1.6.5 |
| menu app 0x40000 + three slots | 0x520000 = 5,373,952 | CrossPoint 2.1.0 with 12,992 bytes to spare |

- The image only has to fit its slot. An update is checked against, or written up to, the size the table gives for the target slot: the card update compares the file with `dest->size` (`CP` `src/network/FirmwareFlasher.cpp` L131-135, L296), and `esp_ota_begin` with an unknown size erases the whole target partition (`IDF` `esp_ota_ops.c` L189-197).
- **Where a menu app could live.** Only in room taken from the app slots or from the last 0x30000. For scale: tinyuf2's factory app partition is 256 KB (`UF2` `ports/espressif/partitions-16MB.csv` L9), Janus's 1 MB (`JAN` `README.md` L110), Launcher's 1.5 MB (`LCH` `support_files/custom_16Mb.csv` L4). Shrinking the two stock slots by 0x20000 each still holds every image listed.
- **Where a spare table or a boot menu record could live.** A partition of its own needs 0x1000 or 0x2000 from the same room. Inference: the flash between the end of a bootloader image and 0x8000 is also unused by anything that follows the table, for a bootloader kept under 28 KB; nothing in ESP-IDF reserves or protects it.
- The 80 KB file system and the core dump partition are read by the hosted firmwares from the table. Whether they tolerate these being moved or shrunk was not read (see "Unverified").

## 5. Buttons, wake source and display of the X4 Pro

**Buttons.** Three GPIO buttons, no ADC ladder: "Left nav button: GPIO0", "Right nav button: GPIO7", "Power button: GPIO3", and Home "via the GT911 touch controller (a capacitive key bit, not a GPIO)"; the three are "plain digital, active-low (INPUT_PULLUP, no ADC rail needed)", confirmed on hardware by the SDK's authors (`SDKM` `docs/xteink-x4pro-support.md` L210-223; profile at `SDK` `libs/hardware/BoardConfig/include/BoardConfig.h` L2176-2182). An earlier ADC ladder reading was wrong for this unit (`SDKM` `docs/xteink-x4pro-support.md` L235-243). Home needs the touch controller powered (GPIO1 high and GPIO2 low) and I2C (`SDK` `BoardConfig.h` L2192-2196), so it is not a button a bootloader can read cheaply.

**GPIO0 is a boot strap.** "It works fine as a button as long as it is not held during reset." (`SDKM` `docs/xteink-x4pro-support.md` L232-233). CrossPoint avoids it for the same reason: "X4 Pro and X4 Classic both map BTN_UP to GPIO0, an ESP32-S3 boot strap, so gate recovery on the non-strap Down key (GPIO7) to avoid a stuck-in-recovery loop." (`CP` `src/main.cpp` L856-859, punctuation adapted).

**CrossPoint already uses a combination at start.** On the X4 Pro, Right (GPIO7) held while the reader is started by the power button opens CrossPoint's SD firmware picker: `recoveryFirmwareMode` at `CP` `src/main.cpp` L861-862, logged as "Recovery firmware mode (DOWN + POWER held at boot)" (L888-890), acted on at L1073-1076. With three buttons, one of them a strap and one the wake pin, the only free single button for a boot menu at start is the one CrossPoint's recovery uses. Escape Hatch's convention is Back + Up, checked inside each firmware (`SDK` `libs/hardware/RecoveryBoot/include/RecoveryBoot.h` L12-14).

**Wake source.** Deep sleep is armed on the power pin through RTC ext1, wake on low, with an RTC pull-up: `armPowerButtonWakeup` calls `armWakeOnPins(1ULL << pin, ...)` (`SDK` `libs/hardware/PowerManager/src/PowerManager.cpp` L77-86), which on the ESP32-S3 uses `esp_sleep_enable_ext1_wakeup(gpioMask, ESP_EXT1_WAKEUP_ANY_LOW)` (L37-68). So the wake pin is GPIO3, ext1, not ext0. The same is observed for the stock firmware (note 1, part 7d). Only the power pin is armed.

**Is a button readable at power-on and at a wake?** As a level on a pin, yes in both cases: the buttons are plain inputs with pull-ups (above), and a bootloader can read a pin (question 1). Three cautions from the sources:

- After an ext1 wake the wake pad is still an RTC IO: "before using these pads as digital GPIOs, users need to reconfigure them by calling the rtc_gpio_deinit function" (`IDF` `docs/en/api-reference/system/sleep_modes.rst` L270). That applies to GPIO3, not to GPIO7.
- CrossPoint enables a hold on all pads for deep sleep (`SDK` `PowerManager.cpp` L186-195) and holds GPIO1 high (`CP` `lib/hal/HalPowerManager.cpp` L139-158). ESP-IDF releases holds in app start-up, not in the bootloader (`IDF` `sleep_modes.rst` L272). Whether a held input pad still reads its live level was not found in a primary source (see "Unverified").
- A click to wake is released within milliseconds: "a click wake is released within milliseconds of boot" (`CP` `src/main.cpp` L848-849). A boot menu button has to be a second button that the user is still holding, or a long hold. CrossPoint itself goes back to sleep when the power button is not held long enough (`CP` `src/main.cpp` L852-854; `CP` `lib/hal/HalGPIO.cpp` L392-414).
- Which button woke the chip is also latched: the ext1 wake status is readable from a register (`IDF` `components/hal/esp32s3/include/hal/rtc_cntl_ll.h` L36). It only ever names GPIO3 here.

**Display.** Controller per batch: "SSD1677, UC8179, or UC8279 (per batch)", 800 x 480, "controller auto-detected at boot" (note 1, part 5, from `SDKM` `README.md` L144); the profile default is SSD1677 (`SDK` `BoardConfig.h` L2155). The stock firmware selects by an NVS value, `hw_calib/screenType` (note 1, part 7a). SPI pins: SCLK 12, MOSI 11, no MISO, CS 13, DC 18, RST 14, BUSY 6 (input, busy high), confirmed on hardware (`SDKM` `docs/xteink-x4pro-support.md` L93-106; `SDK` `BoardConfig.h` L2158-2165). The panel rail needs GPIO1 high (`SDK` `BoardConfig.h` L2255-2259). The SSD1677 develops an image with its built-in waveform, "no custom LUT/voltages/PMIC needed" (L2162-2163).

**A small open driver?** The open drivers are the SDK's: `Ssd1677Driver.cpp` (73,322 bytes of source), `Uc8179Driver.cpp` (43,569) and `Uc8279X4Driver.cpp` (43,960) under `SDK` `libs/display/FreeInkDisplay/src/driver/`, with LUT headers beside them. They are Arduino C++ and include `SPI.h`, `<vector>` and the heap (`SDK` `libs/display/FreeInkDisplay/src/driver/Ssd1677Driver.cpp` L1-24). They suit an app built on the Arduino core, as XType, MicroSlate and Escape Hatch are (note 1, parts 3 and 5). No driver small enough for bootloader space, and no stand-alone "few lines of text" driver for this panel, was found. Draftling drives the same panels from plain ESP-IDF (note 1, part 3f); its driver was not read.

## 6. Deep sleep

- **The bootloader runs on every wake.** After a deep-sleep reset the ROM runs a wake stub if one is registered, and "once the code called via RTC_CNTL_STORE6_REG returns, proceed with boot as if it was a power-on reset" (`IDF` `docs/en/api-guides/startup.rst` L39), which loads the second-stage bootloader from flash (L63). The wake stub "runs immediately as soon as the chip wakes up - before any normal initialization, bootloader, or ESP-IDF code has run" (`IDF` `docs/en/api-guides/deep-sleep-stub.rst` L9), and implementing one "is not mandatory" (L32). It runs before the bootloader, not in place of it. CrossPoint sleeps with `esp_deep_sleep_start()` (`SDK` `libs/hardware/PowerManager/src/PowerManager.cpp` L186-195).
- **`CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP`**, default off: "disables the normal validation of an image coming out of deep sleep (checksums, SHA256, and signature)", and "should not be used in conjunction with using deep_sleep() entry and changing the active OTA partition as this would skip the validation upon first load of the new OTA partition" (`IDF` `components/bootloader/Kconfig.projbuild` L317-334). With it on, the bootloader stores the booted partition in RTC FAST memory and, on a wake, loads that partition again before it looks at the table or otadata at all (`IDF` `bootloader_start.c` L43-49; `IDF` `bootloader_utility.c` L517-528; `IDF` `docs/en/api-guides/bootloader.rst` L172-176). Inference: with this option on, a wake goes back to the firmware that went to sleep whatever the boot menu recorded, so a boot menu that must also work at a wake has to check its button before this shortcut, or leave the option off. Whether the stock X4 Pro bootloader has it on is not known.
- **Telling a wake from a cold start.** `esp_rom_get_reset_reason(0)` in the bootloader (`IDF` `bootloader_start.c` L90). The values on the ESP32-S3: `RESET_REASON_CHIP_POWER_ON` 0x01, `RESET_REASON_CORE_SW` 0x03 (software restart), `RESET_REASON_CORE_DEEP_SLEEP` 0x05, `RESET_REASON_CPU0_SW` 0x0C, `RESET_REASON_CORE_USB_UART` 0x15, `RESET_REASON_CORE_USB_JTAG` 0x16 (`IDF` `components/soc/esp32s3/include/soc/reset_reasons.h` L38-60). Both existing custom bootloaders branch on it: tinyuf2 (`UF2` `ports/espressif/bootloader_components/main/bootloader_start.c` L152-154, L199, L212) and Janus (`JAN` `bootloader_components/main/bootloader_start.c` L59-69, L121).
- **Both kinds of start happen on this reader.** A start by the power button is a deep-sleep wake while the GPIO1 latch holds, and a power-on reset once it has dropped: "the next power-button press cold-boots instead of fast-waking" (`CP` `lib/hal/HalPowerManager.cpp` L139-146). CrossPoint treats both as "power button" (`CP` `lib/hal/HalGPIO.cpp` L447-460). It also restarts itself in normal use, to defragment its heap (`CP` `src/main.cpp` L161-164, L179), which arrives as a software reset.
- **So that the boot menu opens only when the user holds the button:** the reset reason alone cannot be the trigger on this reader, unlike in Janus, where a hardware reset means "menu" (`JAN` `README.md` L82-85). The X4 Pro's normal start is a wake, the same reason a hosted firmware's own sleep produces. The trigger has to be the button level, sampled on power-on and on a wake. The reset reason is still useful for the rest: a software restart keeps the current firmware without a button check, and a count of starts that did not end in a clean sleep can open the boot menu by itself.
- **Time added.** Primary sources give no number for the X4 Pro. A single pin sample is what the stock check does first (`IDF` `bootloader_common.c` L44-47).

## 7. Can a running, unmodified firmware ask for the boot menu?

**Not through dessen.** The app API is one file, `DSN` `abi/freeink.api`, from which the dispatch is generated ("To expose something new, add one line.", L5-6). Every call an app can make, with its number:

- Core: `exit` 0, `wait_event` 1, `refresh` 2, `screen` 3, `random` 4, `device` 5, `panic` 6 (desktop runner only) (L30-41).
- Drawing: `clear` 16, `fill` 17, `fill_round` 18, `stroke` 19, `line` 20, `triangle` 21, `text_box` 22, `measure_text` 23, `line_height` 24, `bitmap` 25, `set_clip` 26, `button_hints` 27, `describe` 28 (desktop only), `back_button` 29 (L45-76).
- Time and identity: `time` 32, `device_id` 33, `random_bytes` 34, `clock` 35, `locale` 36 (L83-87).
- Input: `text_input` 40 (L92).
- Files: `fs_list` 48, `fs_read` 49, `fs_write` 50, `fs_delete` 51, `fs_app_dir` 52, `keystore` 53, `fs_read_at` 54, `image_convert` 55 (L95-108).
- Network: `net_request` 56, `fetch_to_sd` 57, `wifi_connect` 103 (L111-119, L147).
- Crypto: `hash` 64, `aes_cbc` 65, `rsa_keygen` 66, `rsa_encrypt` 67, `rsa_decrypt` 68, `rsa_sign` 69, `pkcs12_parse` 70 (L122-128).
- Board: `backlight` 80, `backlight_get` 81, `battery` 82, `haptic` 83, `accel` 84 (L131-135).
- Launcher: `open_book` 96, `open_settings` 97, `open_browser` 98, `recents` 99, `book_progress` 100, `open_home` 101, `open_app` 102, `recent_shelf` 104, `book_cover` 105 (L139-148).

The same numbers are in `DSN` `sdk/dessen_sysnums.h` L3-61. The host side is the `Services` class (`DSN` `freeink/DessenServices.h` L24-137).

- **Restart the device: no call.** `exit` ends the app. The `open_*` calls end the app and open a CrossPoint screen: reader, another app, settings, file browser, library, plugins, OPDS, file transfer (`CP` `src/activities/plugins/DessenAppActivity.cpp` L251-300). None restarts or switches slots.
- **Raw flash: no call.** The app guide says so: "direct hardware access: no GPIO, no Wi-Fi radio, no flash" (`DSN` `docs/writing-apps.md` L17).
- **NVS: no call.** `keystore` stores "an opaque key for a content path (host-specific key store)" (`DSN` `freeink/DessenServices.h` L60-62); CrossPoint passes it to its book-key store (`CP` `src/activities/plugins/CrosspointServices.cpp` L336-340). Where that store keeps its data was not read.
- **RTC memory: no call.**
- **A file on the SD card: yes.** `fs_write`, `fs_delete`, `fetch_to_sd` and `image_convert` write. In CrossPoint a path is any absolute path on the card: "App paths are SD paths as-is: apps are user-installed from the owner's own card (whole-card policy)." (`CP` `CrosspointServices.cpp` L272-278, L300-307). The binding refuses `.` and `..` components (`DSN` `freeink/DessenFreeInk.cpp` L242-256).

So a dessen app can leave a request as a file on the card and nothing else. A boot menu would have to read the card at a start to see it, and the user would still have to restart the reader by hand. dessen is on CrossPoint's `develop` only as of 2026-12-27 (note 1, part 6).

**Other channels in an unmodified CrossPoint.** None found. Its only slot-switching code is called after it has flashed an image from the card (`CP` `src/network/FirmwareFlasher.cpp` L356), and eenk's guide says CrossPoint has no built-in switcher (note 2, part 3). tinyuf2 shows what a request channel looks like when the app cooperates: the app sets a reset-reason hint and restarts, and the bootloader reads the hint from an RTC register and boots the factory app (`UF2` `ports/espressif/README.md` L61-71; `UF2` `ports/espressif/bootloader_components/main/bootloader_start.c` L196-205). That needs a call in the app, so it is not available to a firmware that must stay as released.

**What is left for an unmodified firmware:** the user holds the button at the next start.

## 8. Prior art

- **ESP-IDF `bootloader_multiboot` example** (`IDF` `examples/custom_bootloader/bootloader_multiboot/README.md` L8-44). Lives in the bootloader. Lists the factory and `ota_n` partitions and boots the one picked on the serial console, at every reset. Guests are stock examples, unmodified. Does not deal with a guest's OTA. Worth copying: the override skeleton. Not usable as is: the menu is serial, and it asks every time.
- **Janus** (`JAN` `README.md` L5-10, L75-122, L138-147). A custom bootloader plus a launcher app in `factory`, first target the M5Stack Tab5. The bootloader picks by reset reason: a self-restart or a deep-sleep wake stays in the guest, a hardware reset opens the menu. The choice is in a 4 KB partition "that only the launcher writes"; the bootloader "never writes flash" and does not use otadata. Guests "need no changes". A guest's own OTA into the next slot is not addressed. Worth copying: bootloader reads, app draws; own record instead of otadata; bootloader built with the oldest guest's ESP-IDF. Does not transfer: "RESET means menu", since the X4 Pro's normal start is a wake and it has no reset button in the sources read.
- **odroid-go-multi-firmware** (`OGO` `README.md` L2-6, L80-82). An app that takes over the device's firmware menu; "Holding B while powering up the device will bring you to the boot menu." On selection "the ESP32's partition table is rewritten to make it seem like the app is the only thing there", so unmodified apps work. OTA by a hosted app is not discussed. Last pushed 2022-10-22, ESP-IDF 3.1 era. Worth copying: the per-app table idea. Open: its power-loss handling was not read.
- **Launcher by bmorcelli** (`LCH` `README.md` L20-22, L67-82, L152-153; `LCH` `support_files/custom_16Mb.csv` L1-5). An Arduino app in a `test` partition at 0x10000 (1.5 MB on 16 MB boards), with hosted firmwares in OTA slots it creates by rewriting the partition table. It selects an app by writing otadata itself and restarting (`LCH` `src/partition_table_model.cpp` L944-989). Hosted firmwares are unmodified images. Its changelog names the problem this reader has: e-ink firmwares "use agressive deepsleep controls to save energy, and by default it used to trigger Launcher bootscreen", with an option to start Launcher only when a button is held at a restart, "Boot Button can't be configured for this function". How it gets control back at each reset, and what a hosted firmware's own OTA does to it, were not traced (see "Unverified"). No X4 Pro port was found in it.
- **tinyuf2** (`UF2` `ports/espressif/README.md` L3, L53-71; `UF2` `ports/espressif/partitions-16MB.csv` L5-10). A customised second-stage bootloader plus a UF2 app in a 256 KB `factory` partition, user firmware in `ota_0`/`ota_1`. The bootloader boots the factory app on a button press after reset, a double reset detected with an RC circuit on a pin, or a reset-reason hint set by the app; it skips these checks on a deep-sleep wake (`UF2` `ports/espressif/bootloader_components/main/bootloader_start.c` L154, L196-232). User firmware is unmodified unless it wants to request UF2 mode. It survives the firmware's OTA because OTA never targets `factory`. Worth copying: small factory app, decision in the bootloader. It hosts one firmware, not two.
- **M5Stack-SD-Updater** (`SDU` `README.md` L83-85, L131-139, L385). A library compiled into each app; at start the app checks a button and loads `menu.bin` from the card or from a second OTA partition. Hosted apps are modified by definition. To avoid here.
- **Escape Hatch and the SDK's RecoveryBoot** (`SDK` `libs/hardware/RecoveryBoot/include/RecoveryBoot.h` L5-32). A recovery firmware in `ota_0` and a check compiled into each firmware. Its own header states the limit: "A truly unconditional GPIO recovery would require a custom second-stage bootloader". To avoid for unmodified guests.
- **XType, MicroSlate, eenk, Draftling, the LowIO X4 dual-boot flasher**: in note 1, part 3, and note 2, parts 3 and 4. All but LowIO switch from inside a firmware; LowIO's button-reading bootloader has no published source.
- **A project named "esp32-multiboot"**: a GitHub repository search for "esp32 multiboot" on 2026-12-27 returned only Janus. Nothing else by that name was read.

## Unverified

Each could not be traced to a primary source, or rests on an inference that needs a reader.

- **That CrossPoint as released starts under a self-built ESP-IDF v5.5.x bootloader on an X4 Pro, and that its updates still work there.** Question 2 lists what is checked and read; nobody has documented the run. From: the spec's open questions.
- **Every row marked "Inference" in the layout table of question 3**, in particular: that CrossPoint's card update would erase its running slot under a one-slot table (read from one function; its callers were not read), that a too-small second slot makes both update paths fail without loss, and that CrossPoint's `% 2` misselects under three OTA slots. Needs a reader or the emulator.
- **That an app never touches flash outside the partitions in its table.** True of the ESP-IDF partition and OTA APIs read here; not checked for every code path of CrossPoint or of a second firmware.
- **Which partition labels CrossPoint looks up for its file system and core dump, and whether it tolerates them moved, shrunk or missing.** Not read.
- **Whether the prebuilt Arduino-ESP32 3.3.x libraries reserve the bootloader's RTC area** (`CONFIG_BOOTLOADER_RESERVE_RTC_MEM`), and where CrossPoint's `RTC_NOINIT_ATTR` values sit. Decides whether a bootloader may keep a failed-start count in RTC memory. The libraries' sdkconfig was not opened this time.
- **Whether the prebuilt Arduino table offset is 0x8000.** Inferred from the ESP-IDF default and from the Arduino upload writing the table at 0x8000 (note 2, part 2); the sdkconfig line was not read.
- **Whether the stock X4 Pro bootloader has `CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP` on.** Its configuration is not published.
- **Whether a pad under deep-sleep hold still reads its live input level in the bootloader, and whether GPIO3 can be read as a digital input before `rtc_gpio_deinit`.** The sleep guide says what an app must do, not what a bootloader sees.
- **Whether holding GPIO0 during a deep-sleep wake puts the ESP32-S3 into download mode.** The start-up guide says straps are checked for "power-on reset, software SoC reset, and watchdog SoC reset" and that a deep-sleep wake proceeds "as if it was a power-on reset" (`IDF` `docs/en/api-guides/startup.rst` L39-41); it does not say whether the strap register is latched again on a wake. The SDK and CrossPoint both treat GPIO0 as unsafe to hold at a start.
- **The erase endurance of the X4 Pro's flash chip.** The chip's part number and datasheet were not read.
- **How long a button check adds to a start on this reader.** No source; the spec asks for a measurement.
- **How Launcher regains control at each reset, and what a hosted firmware's OTA does to it.** Its README says its start screen shows at each power-on; the code path that makes the stock bootloader start the `test` partition first was not found in the files read (`src/main.cpp`, `src/app_registry.cpp`, `src/partition_table_model.cpp`, `src/partitioner.cpp`). The per-board `reboot()` functions were not read.
- **Janus on hardware.** Its claims are its README's. The repository is new (pushed 2026-12-02) and nothing independent confirms them. Its bootloader source was read only for the reset-reason switch.
- **How odroid-go-multi-firmware handles a power loss while it rewrites the table.** Not read.
- **Draftling's panel driver** as a smaller, plain ESP-IDF alternative to the SDK's. Not read.
- **Where CrossPoint's book-key store (the target of dessen's `keystore`) keeps its data.** Not read. It does not change the answer to question 7 unless it is NVS, and even then an app could not address a key a bootloader would read.
- **Everything about a second hosted firmware.** All app-side reading here is of CrossPoint. Stock Licorice and others were not read for how they pick an update slot beyond what note 1 records.

## Sources

All retrieved 2026-12-27.

- espressif/esp-idf, tag v5.5.5 (https://github.com/espressif/esp-idf/tree/v5.5.5): `docs/en/api-guides/bootloader.rst`, `docs/en/api-guides/partition-tables.rst`, `docs/en/api-guides/startup.rst`, `docs/en/api-guides/deep-sleep-stub.rst`, `docs/en/api-reference/system/ota.rst`, `docs/en/api-reference/system/sleep_modes.rst`, `docs/en/api-reference/system/app_image_format.rst`, `components/bootloader/Kconfig.projbuild`, `components/bootloader/subproject/CMakeLists.txt`, `components/bootloader/subproject/main/bootloader_start.c`, `components/bootloader/subproject/main/bootloader_hooks.h`, `components/bootloader/subproject/main/ld/esp32s3/bootloader.ld`, `components/bootloader_support/src/bootloader_utility.c`, `components/bootloader_support/src/bootloader_common.c`, `components/bootloader_support/src/bootloader_common_loader.c`, `components/bootloader_support/src/esp_image_format.c`, `components/bootloader_support/src/flash_partitions.c`, `components/bootloader_support/include/esp_flash_partitions.h`, `components/bootloader_support/include/bootloader_common.h`, `components/app_update/esp_ota_ops.c`, `components/app_update/include/esp_ota_ops.h`, `components/esp_partition/partition_target.c`, `components/partition_table/Kconfig.projbuild`, `components/hal/esp32s3/include/hal/rtc_cntl_ll.h`, `components/soc/esp32s3/include/soc/reset_reasons.h`, `components/soc/esp32s3/include/soc/soc_caps.h`, `components/nvs_flash/include/nvs_bootloader.h`, `examples/custom_bootloader/bootloader_hooks/README.md`, `examples/custom_bootloader/bootloader_override/README.md`, `examples/custom_bootloader/bootloader_multiboot/README.md` and its `bootloader_components/main/bootloader_start.c`. The tag list was read to confirm v5.5.5 exists (v5.5.7 is the newest v5.5 tag).
- crosspoint-reader/crosspoint-reader, `develop` @ 82bb8a3cb7d0d711afc2a3d360c9c61e00d95171: `src/main.cpp`, `src/network/OtaUpdater.cpp`, `src/network/FirmwareFlasher.cpp`, `src/network/OtaBootSwitch.cpp`, `src/activities/plugins/CrosspointServices.cpp`, `src/activities/plugins/DessenAppActivity.cpp`, `lib/hal/HalPowerManager.cpp`, `lib/hal/HalGPIO.cpp`, `lib/hal/HalSystem.cpp`, `partitions.csv`, `platformio.ini`, the submodule pins. Releases list with asset names and sizes (https://api.github.com/repos/crosspoint-reader/crosspoint-reader/releases).
- Free-Ink/freeink-sdk @ 4aee76c9d865acfadceb27cd3d44c725b46d9f57 (pinned by CrossPoint): `libs/hardware/BoardConfig/include/BoardConfig.h`, `libs/hardware/PowerManager/src/PowerManager.cpp`, `libs/hardware/RecoveryBoot/include/RecoveryBoot.h`, `libs/hardware/XteinkDetect/include/XteinkDetect.h`, `libs/display/FreeInkDisplay/src/driver/Ssd1677Driver.cpp`, repository tree with file sizes. `main` @ cd6703041e713ea641fb70086e8ec64529e3a5c2: `docs/xteink-x4pro-support.md`. (`main` has since moved to b13e10ce3987c3f7b2ce0aba9027ffc1b7b7f840, not read.)
- Free-Ink/dessen @ ab09b6073d71b532e55215d8204bf746b216355b (pinned by CrossPoint): `abi/freeink.api`, `sdk/dessen_sysnums.h`, `freeink/DessenServices.h`, `freeink/DessenFreeInk.cpp`, `docs/writing-apps.md`, repository tree. (`master` has since moved to 0a77ec18edd8f07ac2cf5f15196771c6c17b41cf, not read.) Free-Ink/dessen-cli `main` is still 388b8885c2bebd5455932fd402ae49557e9a110a, as in note 1; it defines no host functions and was not read again.
- adafruit/tinyuf2 @ f3de5bf178fde76732909d9031b089962b60a613: `ports/espressif/README.md`, `ports/espressif/partitions-16MB.csv`, `ports/espressif/bootloader_components/main/bootloader_start.c`, directory listing of `ports/espressif/`.
- bmorcelli/Launcher @ 2a5426843e25e101d4f25240bb4df880b386bc95: `README.md`, `support_files/custom_16Mb.csv`, `src/main.cpp`, `src/app_registry.cpp`, `src/partition_table_model.cpp`, `src/partitioner.cpp`, `src/utils.cpp`, repository tree.
- cnf/janus @ 32453bec1159316553c8e17f5642d43f45e1964e: `README.md`, `bootloader_components/main/bootloader_start.c` (reset-reason switch only).
- ducalex/odroid-go-multi-firmware @ 3a9310f13be7a3d3d8f0d87050077c4801a685af: `README.md`.
- tobozo/M5Stack-SD-Updater @ 02559369aa29c7727a06640b727805c45ec1fab5: `README.md`.
- The two notes named at the top, for everything they establish.
- GitHub repository searches "esp32 multiboot" and "esp32 dual boot" (one result and none).
