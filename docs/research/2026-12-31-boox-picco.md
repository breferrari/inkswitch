# Whether the BOOX Picco can hold two firmwares

On 2026-12-31. A note of facts, for ISW-130. It decides nothing. Nothing was tried on a reader, and nobody here has a Picco. What was done here: sources were read at the commits named, the maker's eight firmware files were fetched and read with scripts that only read, and firmwares were started in an emulated Picco: see [what was seen there](#what-was-seen-in-the-emulator). An emulator shows how code behaves, not how a reader does. No file of the maker is in this repository, no picture of its screens, and the scripts are not.

| Short | What |
|---|---|
| `R` | [The recovery project, commit b9b8d78](https://github.com/hersh-gupta/boox-picco-recovery/tree/b9b8d78a2d1156a0b5162ef1ab9f7d20e4ea4a0b): its `README.md`, [`docs/DETAILS.md`](https://github.com/hersh-gupta/boox-picco-recovery/blob/b9b8d78a2d1156a0b5162ef1ab9f7d20e4ea4a0b/docs/DETAILS.md), `fix_picco.py`, and its [release of the maker's parts](https://github.com/hersh-gupta/boox-picco-recovery/releases/tag/boox-stock-parts) |
| `L` | [PiccoLoader, commit e50b62a](https://github.com/dbenjaminb/PiccoLoader/tree/e50b62a2935fd8a88b5b5f1965b1f968b319384a): its `README.md`, [`docs/PROGRESS.md`](https://github.com/dbenjaminb/PiccoLoader/blob/e50b62a2935fd8a88b5b5f1965b1f968b319384a/docs/PROGRESS.md), `boox/README.md` |
| `C` | [CrossPoint, branch `develop`, commit c6539a7](https://github.com/crosspoint-reader/crosspoint-reader/tree/c6539a7ca872b96cd467e8e542360cd30554c408) |
| `K` | [CrossInk, commit b276767](https://github.com/uxjulia/CrossInk/tree/b2767671643ad0daf67d27efe4468ab21749cd92) |
| `Y` | [CrossPlay, commit 806b55b](https://github.com/ma-r-s/crossplay/tree/806b55b822879333dc10e73f50bdb6f160924316) |
| `F` | [Free-Ink's SDK, commit 4aee76c](https://github.com/Free-Ink/freeink-sdk/tree/4aee76c9d865acfadceb27cd3d44c725b46d9f57), the one `C` builds with: [`BoardConfig.h`](https://github.com/Free-Ink/freeink-sdk/blob/4aee76c9d865acfadceb27cd3d44c725b46d9f57/libs/hardware/BoardConfig/include/BoardConfig.h), `InputManager.cpp`, `FreeInkDisplay.cpp`, `PowerManager.cpp`. The profile of the Picco has the same values at f588436, the commit that `K` builds with |
| `M` | The maker's list of firmwares, [`en-data.boox.com/api/firmware/nano/list`](https://en-data.boox.com/api/firmware/nano/list), and the eight files it links, each with the MD5 that the list gives |
| `W` | The maker's page, [booxtiles.com/firmware](https://www.booxtiles.com/firmware): its script `assets/FirmwareFlashPage-CzwqACMa.js` and the English texts in `assets/index-BDqw6B_o.js`, as served on 2026-12-31 |
| `E` | ESP-IDF v5.5.5: [the page on partition tables](https://github.com/espressif/esp-idf/blob/v5.5.5/docs/en/api-guides/partition-tables.rst), [`efuse_reg.h`](https://github.com/espressif/esp-idf/blob/v5.5.5/components/soc/esp32s3/register/soc/efuse_reg.h), [`rtc_cntl_reg.h`](https://github.com/espressif/esp-idf/blob/v5.5.5/components/soc/esp32s3/register/soc/rtc_cntl_reg.h) |
| `G` | GitHub's lists of releases, for sizes and SHA-256: [CrossPoint](https://api.github.com/repos/crosspoint-reader/crosspoint-reader/releases), [CrossInk](https://api.github.com/repos/uxjulia/CrossInk/releases), [CrossPlay](https://api.github.com/repos/ma-r-s/crossplay/releases), [inx-pro](https://api.github.com/repos/obijuankenobiii/inx-pro/releases), [the fork that PiccoLoader starts](https://api.github.com/repos/dbenjaminb/crosspoint-reader-picco-ota/releases). Of these files two were fetched, for the emulator: CrossPoint 2.1.0 and CrossInk 2.1.0 for the Picco. Their SHA-256 are the ones of the lists |
| `Q` | [eink-qemu 0.12.2](https://github.com/serialx/eink-qemu/releases/tag/0.12.2), an emulator of e-ink readers, and its `EINK-QEMU.md`. Its machine `picco` has the chip, 16 MB of flash, a panel with an SSD1677, the three keys, the touch chip TMA525C, a card, the clock chip and one charger |

"Seen on a Picco" below means seen by the authors of `R` or `L` on their own readers, as they write it. This project saw none.

## In short

- **Two firmwares of other projects fit,** beside the menu app, in the one place that the maker's table has for a firmware. Nothing below 0xE0000 has to give room for that: not the maker's recovery app, not the settings.
- **The maker's firmware fits with none of them as it is today.** Version 1.4.0 has 12,237,168 bytes. With the smallest other firmware that is more than the whole flash. Older versions fit only with the recovery app given up, or with more given up, and only as long as they are not updated.
- **The maker's loader checks no signature,** by three sources that agree: the eFuses of one Picco, firmwares of other projects that run, and the maker's own page, which expects Secure Boot to be off on a Picco.
- **The maker publishes full packages since version 1.2.0.** Each holds the loader, the table, an empty `nvs`, `otadata`, the recovery app and the firmware. So the maker's loader and recovery app can be had from the maker. `R` says that the maker's downloads hold only the firmware: that is so for 1.1.1 and 1.0.5, the two it lists.
- **No key is known to lead into download mode.** The way in is a reset over USB. How a Picco that hangs with its USB port closed is reached, nobody wrote down.
- The Picco is sold with more than one touch chip, panel and charger chip, by `F`.
- **In the emulator** the maker's loader starts a released CrossPoint and a released CrossInk from either of two slots inside the maker's app area, and so does this project's loader, with its menu. The maker's recovery app starts when no slot can. A full backup, written back with esptool, gives the same bytes and a flash that starts. That is the code, not a reader.

## The flash as sold

16 MB. The same table is in `R`, in `L` ("read from the device"), in `C` (`partitions_picco.csv`, "read from a retail unit"), in the maker's page `W` as the table it demands, and in each full package of `M`. SHA-256 of the 4 KB at 0x8000: `b6a38bf1…3182ac`, in `L` and in the three packages.

| Name | Type | At | Size | What |
|---|---|---|---|---|
| loader | | 0x0 | 15,424 bytes | the maker's, ESP-IDF 5.5.4 |
| table | | 0x8000 | 0x1000 | |
| `nvs` | data | 0x9000 | 0xC000 | settings, networks, the owner's account (`R`) |
| `otadata` | data | 0x15000 | 0x2000 | which app starts |
| `safeboot` | app, factory | 0x20000 | 0xC0000 = 786,432 | the maker's recovery app |
| `app` | app, ota_0 | 0xE0000 | 0xE70000 = 15,138,816 | the firmware |
| `spiffs` | data | 0xF50000 | 0x80000 = 524,288 | "factory test record", by `R` alone |
| `coredump` | data | 0xFD0000 | 0x10000 | |
| none | | 0xFE0000 | 0x20000 | named by no table. What is there was not found |

## The sizes

The maker's files, from `M`. Each was fetched and its MD5 compared. In each, the checksum and the SHA-256 of every image are right.

| Version | Build | Kind in the list | File | The firmware in it | MD5 of the file |
|---|---|---|---|---|---|
| 1.0.5 | 2959 | update | 9,258,096 | the whole file | `3608c55b…f11342` |
| 1.1.1 | 3738 | update | 10,388,720 | the whole file | `160a4af6…884ca8` |
| 1.2.0 | 3882 | update | 10,444,576 | the whole file | `ad84321d…934e3e` |
| 1.2.0 | 3882 | full | 11,362,080 | 10,444,576 at 0xE0000 | `fb97d81a…823933` |
| 1.3.0 | 3991 | update | 10,557,568 | the whole file | `f3685253…d7f13f` |
| 1.3.0 | 3991 | full | 11,475,072 | 10,557,568 at 0xE0000 | `fa955226…2fe1a7` |
| 1.4.0 | 4157 | update | 12,237,168 | the whole file | `5826ef32…dac1b1` |
| 1.4.0 | 4157 | full | 13,154,672 | 12,237,168 at 0xE0000 | `68a5f120…6d8996` |

- A full file is 0xE0000 bytes longer than the update of the same version. The firmware in it has the same SHA-256 as the update.
- The list calls an update `isIncremental`. It is a whole firmware, not a difference.
- The firmware grew by 2,979,072 bytes from 1.0.5, built on 2026-10-30, to 1.4.0, built on 2026-12-23.

The others, from `G`:

| Firmware | File | Bytes | 64 KB blocks |
|---|---|---|---|
| CrossPoint 2.1.0 | `crosspoint-2.1.0-picco.bin` | 5,358,560 | 82 |
| CrossInk 2.1.0 | `firmware-picco-v2.1.0.bin` | 5,868,160 | 90 |
| CrossPlay 1.16.8 | `firmware-picco.bin` | 7,567,648 | 116 |
| inx-pro 1.3.4, a pre-release | `picco.bin` | 5,026,224 | 77 |
| the fork for PiccoLoader, 2.1.0-ab.3 | `crosspoint-2.1.0-ab.3-picco.bin` | 5,367,984 | 82 |
| the maker's 1.0.5, 1.1.1, 1.2.0, 1.3.0, 1.4.0 | | above | 142, 159, 160, 162, 187 |

## What a slot has to be

- **An app partition starts at a multiple of 0x10000.** Its size is a multiple of 4 KB. A size of 64 KB multiples is asked only with Secure Boot V1 (`E`, lines 220 to 222). Nothing asks where a slot ends.
- **A firmware for this chip is not built for a place in the flash.** The loader maps it to the addresses that the image names. `L` runs the unchanged file of its fork at 0x100000 and at 0x820000, seen on one Picco. inkswitch moves a firmware by 256 KB on the X4 Pro, byte for byte ([what an install changes](../install-and-ways-back.md)).
- A firmware finds its own partition by the address it runs from. Under a table of inkswitch each slot is a partition. CrossPoint 2.1.0 and CrossInk 2.1.0 run so in the emulator, see below. The others were not tried. The maker's has checks of its own, below.
- **The menu app and the record take 0x80000 together:** 0x7E000 and 0x2000, as on the X4 Pro. So one 64 KB block is the unit for all that follows.

## Which pairs fit

The whole flash has 256 blocks. Three cases, each with 8 blocks for the menu app and the record:

| Case | Given up | Blocks for two slots |
|---|---|---|
| A | nothing but the one place for a firmware, 0xE0000 to 0xF50000 | 223 |
| B | A, and the recovery app `safeboot` | 235 |
| C | B, and `spiffs`, `coredump` and the 128 KB that no table names | 246 |

| Pair | Blocks | A | B | C |
|---|---|---|---|---|
| CrossPoint and CrossInk | 172 | yes | yes | yes |
| CrossPoint and CrossPlay | 198 | yes | yes | yes |
| CrossInk and CrossPlay | 206 | yes | yes | yes |
| inx-pro with any of these three | 159 to 193 | yes | yes | yes |
| CrossPlay twice | 232 | no | yes | yes |
| the maker's 1.0.5 and inx-pro | 219 | yes | yes | yes |
| the maker's 1.0.5 and CrossPoint | 224 | no, by one block | yes | yes |
| the maker's 1.0.5 and CrossInk | 232 | no | yes | yes |
| the maker's 1.1.1 and inx-pro | 236 | no | no, by one block | yes |
| the maker's 1.1.1, 1.2.0 or 1.3.0 and CrossPoint | 241, 242, 244 | no | no | yes |
| the maker's 1.1.1, 1.2.0 or 1.3.0 and CrossInk | 249, 250, 252 | no | no | no |
| the maker's 1.4.0 and inx-pro, the smallest | 264 | no | no | no |

- **The maker's 1.4.0 fits with nothing.** 12,237,168 and 5,026,224 bytes are 17,263,392, and the flash has 16,777,216.
- **Two equal slots** would be 111 blocks each in case A, 7,274,496 bytes. CrossPlay does not fit into one. In case B they are 117 blocks, 7,667,712 bytes, and it does, with 100,064 bytes left.
- Case A with CrossPoint and CrossInk leaves 51 blocks, 3,342,336 bytes, for both to grow.
- A pair with the maker's firmware holds only for that version. The next one is larger.

What is lost:

| Given up | Lost |
|---|---|
| nothing (case A) | The maker's firmware, which was in that place. It comes back with a file of `M`, at the price of both others |
| `safeboot` | The recovery screen and the update from the card. The maker's firmware can then not update itself: it says "Cannot enter system recovery mode" (`R`, and the text is in each version of `M`). It comes back with a full package of `M`, with the part in `R`'s release, or with a backup |
| `spiffs` | Not known. `R` calls it a factory test record. The maker's firmware has the path `/spiffs` in it. A full package of `M` does not hold it, so only a backup brings it back |
| `coredump` | The place where a firmware writes the state of a crash |
| the maker's loader and table | Below |

## The maker's loader

Read from the packages of `M`: an image of 15,424 bytes, SHA-256 `1821163a…6c5364`, ESP-IDF 5.5.4, built on 2026-09-14. Its header says DIO, 80 MHz, 16 MB. It is the same file in the packages of 1.2.0, 1.3.0 and 1.4.0, in `R`'s release ("read from an untouched retail Picco") and on the Picco of `L`: the first 32 KB have SHA-256 `9743fe19…23792a` there and in the packages.

- **It starts what `otadata` names, and that can only be `app`.** With `otadata` erased it starts `safeboot`. `R` tried that on a Picco that ran CrossPoint.
- **It checks the SHA-256 of the whole firmware at each start, and at each wake** (`L`, measured on a development board that ran this loader: from a wake to the app it took 975 ms with a firmware of 5.25 MB, and 202 ms with one of 254 KB).
- It prints no log. It switches the flash to QIO while it runs. Before it starts the app it lets go of the two pins of UART0 (`L`).
- No key is read by it, as far as the sources say: the hold of Power and Up is the firmware's doing (`R`: other firmware ignores it).

**Signatures.** None is checked, as far as can be said without a reader:

- One Picco, by `espefuse summary` (`L`): `SECURE_BOOT_EN` false, `SPI_BOOT_CRYPT_CNT` 0, `DIS_DOWNLOAD_MODE` false. One reader, one source.
- Firmwares that nobody signed run behind it: CrossPoint (`L`, `R`), inx-pro (the issue named below), and the small loader of `L`.
- The maker's page `W` reads one bit of the chip before it writes, bit 20 of the register at 0x60007038. By `E` that is `SECURE_BOOT_EN`. If it is set, the page stops: it expects it set on another model of the maker and clear on a Picco, and prints "Device Secure Boot: off (Picco)". It also refuses a file with a signature block for a Picco.
- No file of `M` has a signature block, and no image in them has one behind it.

Not known: whether every Picco sold has these eFuses. Each entry of the maker's list has a field `lockBootloader`, false in all eight, and the name is in each version of the firmware. What the firmware does when it is true was not found out.

## The recovery app, and the maker's update

`safeboot` is an app of its own, project `nano_reader`. Read from its texts in the packages, and not from its code:

| From | Version | Bytes |
|---|---|---|
| a retail Picco (`R`, `L`) | 0.0.1+2621 | 689,984 |
| the full package of 1.2.0 | 1.0.1+3870 | 694,416 |
| the full package of 1.3.0 | 1.0.1+3888 | 694,544 |
| the full package of 1.4.0 | 1.0.1+4219 | 694,544 |

- **It installs a firmware from the card.** It looks in the folder `/update`, checks the image, its chip and its hash, refuses a file "larger than app partition" and a recovery image, writes into the app partition, and sets the start back to the app. It calls itself "Recovery v1.0" and the job "TF Card Update".
- **The maker's own update goes through it.** The firmware downloads to `/update/firmware.bin`, writes a marker `/update/.ota_pending`, checks the recovery image, and restarts into `safeboot`. These texts are in every version from 1.0.5 to 1.4.0.
- **Before the download the firmware compares the table:** "partition layout mismatch, refuse download". With what it compares was not found out.
- Under the maker's firmware, Power and Up held for about 10 seconds open it (`R`, `W`). It keeps the USB port, so esptool reaches the chip from there (`R`, seen on a Picco).
- Whether an update of the maker's firmware also renews `safeboot` was not found.

**Does the maker's update work from another slot?** Not known, and nobody tried. What speaks against it: the firmware compares the table first, `safeboot` writes into "the app partition", and how it finds that partition was not read. With the maker's table kept, its update writes up to 12 MB at 0xE0000, over whatever else is there.

## What is lost if the loader and the table are replaced

inkswitch on the X4 Pro replaces both. On a Picco that would mean:

- The maker's loader is gone from the reader. It is in each full package of `M`, in `R`'s release, and in a backup.
- **The maker's page refuses an update:** in its mode "Update app partition only" it reads the table and stops unless the six entries have the maker's names, types, places and sizes (`W`). Its other mode, the full one, does not read the table: it writes a full package from 0.
- The tools of `C`, `K` and `Y` write at 0xE0000 and expect the maker's table. Under another table that address is the middle of something else.
- `safeboot` keeps its bytes if nothing is written there. Who would start it then is a question of the new loader.

`L` goes another way: it changes nothing below 0xE0000 and puts a small loader of its own at the start of `app`, which the maker's loader starts like a firmware. Behind it are two copies of one firmware, 0x720000 each. Seen on one Picco: install, reading, sleep and wake, and an update in each direction. It needs a build of the firmware that confirms itself, so it is not a way for firmwares as released. Its sizes: 64 KB for the loader and 64 KB for its state.

## Each way back

| Way | What it restores | Who tried it |
|---|---|---|
| **A full backup,** written back from 0 | everything in the flash, the settings and the account included | The backups were made: by `L` twice, with the same hash, and by `R`'s script on each run. That one was written back to a Picco is in no source read |
| **The recovery project `R`** | the loader, the table, `otadata`, `safeboot`, and a firmware if none is left. It clears `nvs` when it has to write the table. Before it writes it reads the whole flash and compares | Its author, on Windows: the recovery screen brought back on 2026-12-02, and a Picco that kept restarting repaired by hand on 2026-11-29. One more owner, in [its issue 1](https://github.com/hersh-gupta/boox-picco-recovery/issues/1). The script from end to end on a stuck Picco, and Mac and Linux: not tried, by its own README |
| **The maker's full package,** by the page `W` in its full mode or by esptool at 0 | the loader, the table, `otadata`, `safeboot` in a newer version, and the firmware. `nvs` is written empty: settings, networks and the account are gone. `spiffs`, `coredump` and what lies behind the firmware stay as they are | Nobody, in the sources read. The page says before it writes: "Flashing erases all Flash data, including Wi-Fi credentials, Bluetooth pairings, and user settings" |
| **The maker's update file,** by the page in its other mode or by esptool at 0xE0000 | the firmware alone | `R` installs 1.1.1 so. It needs the maker's table |
| **A firmware of another project** at 0xE0000 | that firmware alone | `C`, `K`, `Y`, `L` |

Which statement is right. `R` and [an issue of inx-pro](https://github.com/obijuankenobiii/inx-pro/issues/39) say that the maker's downloads hold only the firmware, and that the maker's page cannot bring `safeboot` back. Both were written by 2026-12-02. The list `M` has full packages since 2026-12-06, for 1.2.0, 1.3.0 and 1.4.0, and the page has a mode for them. So a reinstall from the maker's site can bring back every partition but `spiffs` and `coredump`, and it empties `nvs`. Read from the files and the page's script, and not tried.

The page tells the owner to open the recovery screen first. On a reader without `safeboot` that cannot be done. The script then tries a reset over USB too. Whether that works was not tried.

## The way into download mode

- **A reset over USB,** the one esptool does by itself, with no key. Seen on a Picco that ran CrossPoint (`L`), and from the recovery screen (`R`).
- **Under the maker's firmware the port is hidden.** By `R` it is there for about a second after power-on, and its script catches it then, seen on two days. The page `W` opens a port with the ids 303A:4001 at 1200 baud to ask the firmware for it, and then wants the port picked again. Which of the two holds for which version was not found.
- **No key for it is known.** On this chip GPIO0 held low at a reset opens download mode. By `F` GPIO0 is no key on the Picco: it switches the power of the card, the panel and the sensors. No source names a reset button.
- `Y` describes one more way: the reader off, Power and Up held for about ten seconds while the cable is connected. By `W` that hold opens the recovery screen, so it needs `safeboot`.
- USB ids: 303A:1001 in download mode and while CrossPoint runs (`L`). `R` names the same id.
- **What follows for a loader or a menu app that hangs:** if it leaves the chip's own USB port as it is, the reset over USB still works. If it restarts in a loop, the port comes and goes, and a tool has to catch it. `L` names that as its main risk. Nothing here was tried.

## What the menu app would need

All of it is from `F`, whose profile says that it was read out of the maker's firmware, builds 2621 and 2912, "not from vendor sources or a datasheet". `F` marks Up and Down as confirmed on hardware. `L` saw CrossPoint with this profile start on one Picco: touch, charger, clock, card, light, and the panel SE0400NQW47.

| Part | By `F` |
|---|---|
| Chip | ESP32-S3, 16 MB of flash, 8 MB of PSRAM on eight lines. `L` read: revision v0.2, flash by GigaDevice, PSRAM inside the chip |
| Panel | 800 x 480, 3.97 inches, held upright. Two kinds: panels with an SSD1677, and the SE0400NQW47, driven as an SSD2677. The driver asks the panel which it is |
| Panel pins | clock 48, data 47, CS 18, DC 17, reset 16, busy 15. No line back, and no power pin of its own |
| Power | **GPIO4 keeps the reader on.** The firmware sets it high first and holds it through sleep. If it dips, the power is cut. GPIO0, low, gives power to the card, the panel and the sensors |
| Keys | Power on 2, pressed is low, and it wakes the chip. Up on 21, Down on 9. One more input on 5, its use not known. A slide switch on 6 |
| Touch | Two kinds: a Parade TMA525C at 0x24, and on newer readers a FocalTech FT6336U at 0x2E. Bus: data 7, clock 8, interrupt 11, reset 10. The firmware tries both |
| Same bus | clock chip at 0x51, motion sensor at 0x6A, light at 0x38, charger at 0x03, or another charger at 0x49 on some readers |
| Card | SDMMC with four lines: clock 41, command 42, data 40, 39, 44, 43 |
| Battery | no gauge. A voltage on pin 1 |

Beside the pins, by what inkswitch has today:

- **A driver for each of the two touch chips.** The menu app has one for the GT911 of the X4 Pro.
- The panel goes through the same SDK as on the X4 Pro. The SSD1677 driver is used there already. The SSD2677 one is not.
- **GPIO4 before anything else.** The loader checks an image before the menu app runs, and on this reader the owner may have to hold Power that long. How long the power stays without GPIO4 was not found.
- A loader for this reader has DIO and 80 MHz in its header. The one for the X4 Pro has 40 MHz.
- inkswitch's loader opens the menu after a power-on or a reset from outside, and goes on after a wake. Which of these a press of Power is on a Picco, from off and from sleep, is not known. Neither is what the hold of Power and Up does to the chip.
- The X4 Pro has three keys for the menu. The Picco has Power, Up and Down, and the touch.
- CrossPoint offers no update of its own on the Picco (`C`, `SettingsActivity.cpp`), and CrossPlay does not either (`Y`). Whether they would under a table with two slots was not read.

## What was seen in the emulator

With `Q`, version 0.12.2, machine `picco`, on an Apple silicon Mac. Every run had no network, a card of 64 MB with FAT32, and a flash image of 16 MB put together for it: nothing was written to a reader. "Picture" means the panel of the emulator, saved and looked at. The log is the chip's own serial line and its USB console.

**None of this was seen on a Picco.** The emulator has one kind of panel, one touch chip and one charger. Its flash names another maker than the one `L` read. It does not have the power latch as a reader has it, and no USB cable.

The files: the maker's from `M`. CrossPoint 2.1.0, `crosspoint-2.1.0-picco.bin`, SHA-256 `197207c5…134f3f1d`. CrossInk 2.1.0, `firmware-picco-v2.1.0.bin`, SHA-256 `fbc61fea…a66bcb35`. Both hashes are the ones of `G`. This project's loader and menu app were built from this repository at 7296410, the menu app with a file of the Picco's pins that is not in the repository.

### The maker's loader and its recovery app

| Flash | Seen |
|---|---|
| The full package 1.4.0, the rest empty | The chip's ROM loads the maker's loader: `entry 0x403c8898`. Neither the loader nor the firmware writes a line. After about 60 seconds the panel is drawn. Picture: the maker's choice of a language |
| The full package 1.3.0 | The same, after about 100 seconds. On its first start the firmware wrote to `nvs`, `otadata` and the first 8 KB of `spiffs` |
| 1.4.0, `otadata` erased | The recovery app: `[RECOVERY] boot recovery partition`. Picture: "Restart", "Firmware Update", "Recovery v1.0". Nothing written |
| 1.4.0, the app area erased | The recovery app: `app descriptor read failed`, `appBootable=0` |
| 1.4.0, one byte of the firmware changed | The recovery app. So the loader checks the hash of the image, and falls back |
| 1.4.0, Power and Up held from power-on | The maker's firmware starts, restarts the chip (`rst:0xc`), and the recovery app runs: `app partition ok ver=1.4.0+4157`, `appBootable=1`. So the hold is read by the firmware, here |
| 1.4.0, Power and Up held for 12 seconds while it runs | A panel "Power Off". No restart |
| 1.4.0, the app area and `safeboot` erased | The loader restarts without end: `rst:0x3 (RTC_SW_SYS_RST)`, some thousand times a second. Nothing is drawn. This run shows that a trial here can fail |

The 60 seconds are the emulator's: by `Q` the maker's firmware waits that long there after a check that fails without a network.

### One firmware, as released, at 0xE0000

Behind the maker's loader, table and recovery app, in place of the maker's firmware.

| Firmware | Seen |
|---|---|
| CrossPoint 2.1.0 | `[MAIN] Device: picco`, `[SD] SDMMC card mounted`, `[EPD] Picco panel DEPG0397`. Picture: its home screen |
| CrossInk 2.1.0 | After a power-on: `Wake route: AfterUSBPower`, `returning to sleep`, nothing drawn. After a press of Power: `Wake route: PowerButton`, the card mounted. Picture: "What's New v2.1.0" |

Each wrote to one block of `nvs`, at 0x9000, and to nothing else in 45 seconds.

### Two slots inside the maker's app area

The table for it: everything below 0xE0000 as sold, then `app0` at 0xE0000 and `app1` at 0x7D0000 with 0x6F0000 each, the menu app at 0xEC0000, its record at 0xF3E000, and `spiffs` and `coredump` where they are. The two firmwares are the released files, unchanged.

| Loader | Table | Seen |
|---|---|---|
| The maker's | `safeboot` kept as the factory app, `otadata` names a slot | CrossPoint starts from the first slot and from the second, CrossInk from the second: the same lines and pictures as alone. **The maker's loader reads a table that is not its own** |
| The maker's | the same, the named slot empty | It starts the other slot |
| The maker's | the same, both slots empty | The recovery app: `running=0x00020000 boot=0x007d0000 appBootable=0` |
| ESP-IDF 5.5.5 as released, the one `Q` brings | the same | CrossPoint starts from the second slot |
| This project's | the same | `[boot] inkswitch loader: reset reason 1, by hand`, then the recovery app. This loader starts the factory app after a power-on, and here that is `safeboot` |
| This project's | no entry for `safeboot`, the menu app as the factory app, but its place empty | `image at 0xec0000 has invalid magic byte`, then the slot that `otadata` names: CrossPoint and CrossInk, each from the second slot |
| This project's | the same, with the menu app | Picture: "Choose a firmware", two entries. Up moves (`menu: at 0`), Power starts: `menu: start app0`, `reset reason 12, restart`, then CrossPoint. Left alone, it starts the last used one after 30 seconds |

More from these runs:

- **`nvs`, `spiffs` and the card are found** from either slot. CrossInk logs `spiffs offset=0xf50000 size=0x80000`. Both mount the card. Both write to the one `nvs`: they share it.
- Neither firmware wrote to the table, to `otadata` or to the other slot in these runs. No update was started. By their sources both take the next slot for an update (`esp_ota_get_next_update_partition`), so under this table an update would go over the other firmware. inkswitch has an answer to that on the X4 Pro. It was not tried here.
- Sleep and wake under this project's loader: Power held in CrossPoint gives its sleep screen, a press gives `rst:0x5 (DSLEEP)`, `reset reason 5, wake`, and CrossPoint again without the menu.
- The menu app drew with the pins of `F` and the SSD1677 driver it has. It logs `no touch chip answers`: it has no driver for the TMA525C. The keys were enough.
- This project's loader has 40 MHz in its header, the maker's 80 MHz. The emulator does not tell them apart.
- The maker's firmware was not tried from a slot. Version 1.4.0 fits in none.

### What can start from inside the app area

- **This project's loader, put at 0xE0000, does not start:** the maker's loader goes to the recovery app. A loader is no app image.
- **The menu app, put at 0xE0000, starts** behind the maker's loader and draws: `inkswitch boot menu`, `menu record: cannot be read`, `menu: shown`. Under the maker's table it has no record and no slots.
- **It cannot hand over.** The menu app writes its choice to `otadata` and restarts, and the loader starts what is named (`menu/main/slots.c`, `menu_main.c`). The maker's loader knows one slot under its own table, the whole area from 0xE0000. An image at another place inside it is nothing it can be told to start.
- So that way takes a loader of its own inside the app area, as `L` has it: an app image of at most 64 KB that copies a second loader into memory, which then reads a table or a state of its own. Nothing of that is in `bootloader/` or `menu/`. It was not built here.
- A third way shows in the table above: **the maker's loader kept, and only the table changed.** It starts either slot by `otadata` and falls back to `safeboot`. It opens no menu by itself. The maker's page refuses its update then, as under any table not the maker's.

### A backup through download mode

The emulated chip was started in download mode, with esptool 5.7.0 on a socket of the same computer, as `tests/emulator/chip.py` does it.

| Step | Seen |
|---|---|
| A flash in which the maker's 1.4.0 had run was read whole | 16,777,216 bytes, the same as the file behind the chip |
| This project's loader, the table with two slots, `otadata`, CrossInk and CrossPoint were written | `Hash of data verified`. 11,027,180 bytes differ from the backup: the trial could have failed |
| The backup was written back from 0 | The flash is the backup again, byte for byte |
| That flash was started | The maker's firmware, as before the change |

Times mean nothing here: the emulator was slow, and other work ran beside it.

### A loader that restarts without end

The emulator shows the loop on the serial line, and it shows that the chip in download mode reads and writes a flash whose content starts nothing: the table was read from such a one. **It cannot show the way in.** Its download mode is set when it starts, not by a reset over USB: a socket has no such lines. Whether esptool catches a Picco that restarts some thousand times a second is a question for a reader.

## Still open in the emulator

The work was stopped here. These the emulator can answer, and has not:

- The maker's full package, written at 0 with esptool over a flash that holds two other firmwares: the same bytes, and does it start. The write was begun and stopped before its end. The package put into an empty flash by a script does start, see above.
- The maker's full package 1.2.0. Only 1.3.0 and 1.4.0 were started.
- An update that a firmware starts by itself, from the card or the network, under the table with two slots: where it writes, and what this project's loader does then.
- CrossInk from the first slot under this project's loader, and the menu's touch, which needs a driver for the TMA525C first.
- The installer of this project against the emulated Picco. It has no profile for it, and none was made.
- CrossPlay and inx-pro. Neither was fetched.
- A loader of its own inside the app area, as `L` has it. None was built.

## What only a real Picco can show

Nothing of this holds up the next step. It is one list, for the day a Picco is at hand.

- **The eFuses:** that `SECURE_BOOT_EN`, `SPI_BOOT_CRYPT_CNT`, `DIS_DOWNLOAD_MODE`, `ENABLE_SECURITY_DOWNLOAD`, `DIS_USB_SERIAL_JTAG` and `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE` are all 0 on a Picco as sold today. `L` read one reader.
- **The way into download mode:** by a reset over USB from each state, from a loader that restarts without end, and with which USB ids. The emulator has no cable.
- **The power:** how long it stays before GPIO4 is high, and what a press of Power is to the chip, from off and from sleep. The emulator gave a power-on and a wake from sleep, as its model has them.
- **The other kinds:** the panel SE0400NQW47, the touch chip FT6336U, the second charger. The emulator has one of each.
- **The flash at speed:** a loader with 40 MHz or 80 MHz in its header, and how long a backup and a write take.
- That a backup, written back, makes a Picco as it was, and that the maker's page takes it from there.
- What is in a reader as sold beside the maker's package: `spiffs`, and the 128 KB behind 0xFE0000.

The commands for it only read. The first one restarts the reader into download mode, so close a book first.

```sh
esptool --port <port> --after no-reset flash-id
esptool --port <port> --before no-reset --after no-reset get-security-info
espefuse --port <port> --before no-reset summary
esptool --port <port> --before no-reset --after no-reset read-flash 0 0x1000000 picco-1.bin
esptool --port <port> --before no-reset --after no-reset read-flash 0 0x1000000 picco-2.bin
shasum -a 256 picco-1.bin picco-2.bin
```

Then press Power, or pull the cable, to start the reader again. Never run a command of `espefuse` that begins with `burn`.

**The two files hold the Wi-Fi passwords and the account of the owner. They stay private:** not in an issue, not in a chat, not on a public server. Only what the commands below print is for others.

```sh
head -c 15424 picco-1.bin | shasum -a 256               # the loader: 1821163a…6c5364 if it is the maker's
dd if=picco-1.bin bs=4096 skip=8 count=1 | shasum -a 256   # the table: b6a38bf1…3182ac if it is the maker's
dd if=picco-1.bin bs=4096 skip=32 count=192 of=safeboot.bin && esptool image-info safeboot.bin
dd if=picco-1.bin bs=4096 skip=224 count=3696 of=app.bin && esptool image-info app.bin
dd if=picco-1.bin bs=4096 skip=3920 count=128 | shasum -a 256   # spiffs
dd if=picco-1.bin bs=4096 skip=4064 count=32 | xxd | head       # the 128 KB that no table names
```

One Picco answers for one Picco.
