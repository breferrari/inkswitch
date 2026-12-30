# What an update of a firmware does under inkswitch

A firmware that updates itself writes the new version into the slot it does not run from. With two firmwares, the other one is in that slot.

**So inkswitch marks both slots as read-only once two firmwares are on the reader.** A firmware that keeps to the mark refuses its own update then, and the other one stays as it is.

**To update a firmware:** download its new file on a computer, and give it to `inkswitch add` with the slot of that firmware:

```sh
inkswitch add new-version.bin --slot 2 --backup before-the-update.bin
```

With one firmware there is no mark: it updates itself into the other slot, as without inkswitch. That holds too where both slots have a version of it, as after an update of its own. inkswitch goes by what the two images say they are, and says so before it writes. A firmware made from another one that still calls itself by the other's name would be taken for the same. If you add a second version with `inkswitch add` or `setup`, both are there to stay, and the slots are marked.

## Who keeps to the mark

ESP-IDF, which these firmwares are built with, refuses the write from version 5.2 on. The command says before its yes when a firmware was built with an older one, or when that cannot be read. The mark is no lock: a firmware can go past ESP-IDF.

| Firmware | Built with | Update from the card | System font |
|---|---|---|---|
| CrossPoint 2.1.0 | 5.5.5 | refused | none was found in the source. Its fonts stay on the card |
| CrossInk 2.1.0 | 5.5.5 | refused | none was found in the source |
| XT Licorice 26102901 | 6.1 | refused | refused |

Tried in the emulator on 2026-12-30, each in both slots beside another firmware: not one byte of the other slot changed, and the firmware started, slept and woke as before. An update over Wi-Fi was not tried. By the source of CrossPoint and CrossInk it goes through the calls that refuse. [How it was tried](research/2026-12-30-keep-one-firmware-from-the-other.md).

A reader from before the mark gets it with the next `inkswitch add`, `setup` or `update`. **Without the mark an update replaces your other firmware**, and `inkswitch add` with its file brings it back. The boot menu names it when it opens next. The rest of this page is about that case.

Everything below on CrossPoint, CrossInk and HA Paper was **read in the source of each project, at the version named, and not tried on a reader**. Read on 2026-12-29. The stock firmware was **tried in the emulator** on 2026-12-30. Each project may change it.

## Without the mark, in short

| Way | CrossPoint 2.1.0 | CrossInk 2.1.0 | HA Paper 0.3.1 | XT Licorice 26102901 |
|---|---|---|---|---|
| Over Wi-Fi, on the reader | the other slot | the other slot | the other slot | not tried |
| From a file on the card | the other slot | the other slot | none | the other slot |
| Its installer in a browser | the other slot. inkswitch stays | the other slot. inkswitch stays | **takes inkswitch off** | not looked at |
| With esptool, as the project describes it | the first slot, whichever is in use. inkswitch stays | not described | **takes inkswitch off** | not described |
| A system font | not looked at | not looked at | not looked at | the other slot, without `otadata` |

"The other slot" means: that slot, and the 8 KB that say which slot starts (`otadata`). The loader, the partition table, the boot menu and the settings stay.

## CrossPoint 2.1.0

- **Over Wi-Fi.** It writes the next slot and names it through ESP-IDF's own functions ([OtaUpdater.cpp](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/src/network/OtaUpdater.cpp)).
- **From the card.** It checks the file, writes the next slot, and writes `otadata` itself, without ESP-IDF's check of the image ([FirmwareFlasher.cpp](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/src/network/FirmwareFlasher.cpp), [OtaBootSwitch.cpp](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/src/network/OtaBootSwitch.cpp)). Its source uses that switch for nothing else. Its web server, on the reader, starts no update.
- **In a browser.** The page reads the partition table that is on the reader, writes the slot that does not start now, and names it in `otadata` ([flasher.js](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca0ec20a8fa352ffd8090397b5314f6622d/src/lib/flasher.js), `flashFirmware`). So inkswitch's loader, table and menu stay. **Its repair tool is another matter:** that one writes a loader and a table, and takes inkswitch off.
- **With esptool.** [Its README](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/README.md) writes the file to 0x10000. Under inkswitch that is the first slot, and `otadata` stays. So it may replace the other firmware, and if the second one was in use, that one still starts.

## CrossInk 2.1.0

- **Over Wi-Fi.** It downloads the file to the card, checks it, writes the next slot, reads it back, and writes `otadata` itself ([OtaUpdater.cpp](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/network/OtaUpdater.cpp), [FirmwareFlasher.cpp](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/network/FirmwareFlasher.cpp)).
- **From the card.** The same from the check on.
- **In a browser.** Its page, Inky, reads the partition table that is on the reader, writes the slot that does not start now, and names it in `otadata`, as CrossPoint's does. Read in [the version for one's own server](https://github.com/uxjulia/inky-self-hosted/blob/113ab80d3710a215b84ef639583aabcda6c68940/frontend/src/lib/flasher.js). Whether the public page is the same was not looked at.
- It writes only if there are exactly two slots, and if the version it runs from is no longer on trial. inkswitch's table has two.
- **The new version is on trial** until CrossInk itself says that it came up ([PendingFirmwareBoot.cpp](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/platform/PendingFirmwareBoot.cpp)).

## HA Paper 0.3.1

- **Over Wi-Fi, or a file sent to its web page.** The next slot, through Arduino's `Update` ([ota.cpp](https://github.com/daangeijs/ha-paper/blob/v0.3.1/firmware/src/net/ota.cpp)). The new version counts only after 60 seconds of running with a network ([ota.h](https://github.com/daangeijs/ha-paper/blob/v0.3.1/firmware/src/net/ota.h)). If it restarts before that, or finds no network in 10 minutes, the version before it starts again.
- **Its web console** has a partition of its own, `www` ([www_ota.cpp](https://github.com/daangeijs/ha-paper/blob/v0.3.1/firmware/src/net/www_ota.cpp)). inkswitch's table has none, so that part is not written.
- **In a browser or with its script.** Both write a loader, a partition table, `otadata`, the app, and the web console at 0xC90000 ([FLASHING.md](https://github.com/daangeijs/ha-paper/blob/v0.3.1/docs/FLASHING.md)). That takes inkswitch off, and the last part lies inside inkswitch's second slot. For HA Paper beside another firmware, use `inkswitch add`.

## XT Licorice 26102901, the stock firmware

- **From the card.** The other slot, and the new version is on trial until it reached its home screen.
- **A system font that you install** is written into the other slot too, over the firmware that is there. The menu then shows that slot as empty. `inkswitch add` brings the firmware back. One start of Licorice after that left it alone. A later update of Licorice may write the font there again: that was read in its code, and not tried.
- **Over Wi-Fi.** Not tried, because it needs the maker's server.

What was done and seen is in [the proof](proofs/stock-update-in-the-emulator.md).

## When the menu opens after an update

An update is on trial at first. If the new version does not say that it works, the loader goes back to the firmware that ran before, and the menu says once that an update was undone. What the update overwrote is gone all the same.

**After an install over the cable the reader may stand still, with the old picture.** That is no damage. The pages of CrossPoint and CrossInk do not restart an X4 Pro: [CrossPoint's](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca0ec20a8fa352ffd8090397b5314f6622d/src/pages/install/FlashTools.jsx) says in its source that it "can't be rebooted over serial", and both ask the owner to unplug the cable, connect it again, and hold Power. esptool's usual restart left one reader standing too, [as was seen](proofs/two-firmwares-on-a-reader.md#the-restart-at-the-end-of-a-command). Take the cable off and press Power.

By the loader's rule the boot menu opens then, and the new version starts when you choose it, or after 30 seconds. Nobody tried that yet after such an install.

## If inkswitch is gone

The reader then starts without a menu, with what the other installer wrote. Two ways lead back:

- `inkswitch restore` with your newest backup: everything as it was then.
- `inkswitch check`, and if it finds nothing against it, a new `backup` and `install`. If the partition table is that of another project, `check` refuses, and `restore` is the way.
