# Data model: Boot menu

## Record (partition `iswrec`, two sectors)

Two copies, one per sector. The newer valid one counts, and a write goes to the other, so a cut write loses nothing.

Version 1 has 252 bytes, from the start of its sector. Numbers are little-endian. [`common/include/isw_record.h`](../../common/include/isw_record.h) is the definition in C, and [`common/testdata/`](../../common/testdata/README.md) has a record that every reader of the format is tested with.

| Field | At | Bytes | Meaning |
|---|---|---|---|
| magic | 0 | 4 | `ISWR`. Tells a record from erased flash |
| version | 4 | 2 | 1. Tells a later format |
| length | 6 | 2 | Of the whole record with its CRC, so that the CRC of a later format can be checked |
| sequence | 8 | 4 | Higher is newer, and 0 follows the highest number |
| chosen | 12 | 1 | The slot the owner chose last, 0 or 1 |
| mode | 13 | 1 | 0. It was for a setting that is gone: 1 is still valid, and nothing depends on it |
| unused | 14 | 1 | 0. It was for a count of failed starts, which is in a register now. Any value is valid, and nothing depends on it |
| layout changed | 15 | 1 | 1 if an update overwrote a firmware that is in neither slot now. The menu app sets it |
| otadata seen | 16 | 2 x 4 | For each entry of otadata: its sequence, if it is of an update that was undone and the owner was told, or that was undone before the installer wrote the record. All ones for every other entry. The menu app tells of an undone update once by it, and forgets it when another image comes into that slot, or when the entry is not an undone one any more |
| identity of slot 0, slot 1 | 24, 120 | 2 x 96 | For each slot: the name (32) given when the firmware was installed, the version (32) found in the image last seen, empty if none was, and the SHA-256 (32) that image carries |
| displaced | 216 | 32 | The name of the firmware that was overwritten, the first one if there were more |
| crc | 248 | 4 | CRC-32 over all bytes before it |

A change of the record itself, or of its size, needs a new version: readers have records.

**Behind the record,** in the same sector, and only while it is known:

| Field | At | Bytes | Meaning |
|---|---|---|---|
| displaced hash | 252 | 32 | The SHA-256 that the image of the overwritten firmware carried |
| its crc | 284 | 4 | CRC-32 over the 36 bytes before it: the record's crc and the hash |

It is written together with the record, and is there from the opening of the menu that finds a firmware overwritten until that one is back or `add` fills the slot. The hash is the one that the record had for the slot: from the installer, which checked the image, or from the end of the image that the menu app found there. If this part is damaged, cut off or not there, the hash is not known, and the record counts all the same. A menu app or an installer from before it reads the record as ever, and leaves the hash out when it writes the next one. That is why it needs no new version: the record keeps its size and its meaning, and whoever does not know this part loses nothing that the record says. Its crc covers the record's, so it is never taken for that of another one.

**Which sector counts.** The valid one with the newer sequence. With equal numbers it is the first. A record with a right CRC but a slot or a mode that does not exist is not valid.

**Where a write goes.** Always to a sector that does not hold the newest valid record. So a write that is cut never costs the record that counts.

**A record of a later version** has the right magic, a higher version, and a right CRC over its length. Anything else with a high version number is damaged. Its fields are not read, and the answer says that it is there: alone, or beside a record of ours, whose choice may then be old. The next write overwrites it, and the first sector if both hold one ([decision-5](../../backlog/decisions/Overwrite-the-record-of-a-later-version-when-a-choice-has-to-be-written.md)). This needs parts of two versions on one reader. The loader and the menu app read one format, so they are installed together or not at all, and a new version of the format is a change to both.

## Reader profile (`profiles/<model>/`)

`reader.toml`: chip and revision range, flash size, the table as shipped, how to get into download mode, and the model's USB id. `partitions.csv`: the table inkswitch writes. `pins.h`: the pins the menu app uses. A gesture for the boot menu gets its place when proof P5 has found one.

## Hosted image

Read, never stored apart from the kept copy: the ESP image header, the app description (name, version, build date), the size and the SHA-256.

The name shown is not in this list: it is in the record. Where the version is when the app description does not say it, a data file in `profiles/` says for each known firmware.

## Originals (on the computer)

The flash from 0 to the end of the partition table, as it was before the first install, with a small TOML file beside it: a format number, the length, the SHA-256, the model, the MAC address and the date in UTC. The length comes from the profile. It is taken from the checked backup, and never repaired. It is not made when a partition of the table begins before its end, or when the backup holds inkswitch's own loader, as it does when inkswitch is installed again. The image holds no saved networks. The description has the MAC address, so both files are for their owner only, like the backup.

## Backup (on the computer)

The flash as one file, with a small TOML file beside it: a format number, the length, the SHA-256, the chip's MD5 of the same range, the model, the chip and its revision, the MAC address, the date in UTC, and the version of esptool that compared it with the chip. The MAC address tells a backup of another reader. The program never shows it, and the text file is as private as the backup. It holds what the reader holds, saved networks included, and the installer says so.
