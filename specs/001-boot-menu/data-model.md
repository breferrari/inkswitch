# Data model: Boot menu

## Record (partition `iswrec`, two sectors)

Two copies, one per sector. The newer valid one counts, and a write goes to the other, so a cut write loses nothing.

Version 1 has 220 bytes, from the start of its sector. Numbers are little-endian. [`common/include/isw_record.h`](../../common/include/isw_record.h) is the definition in C, and [`common/testdata/`](../../common/testdata/README.md) has a record that every reader of the format is tested with.

| Field | At | Bytes | Meaning |
|---|---|---|---|
| magic | 0 | 4 | `ISWR`. Tells a record from erased flash |
| version | 4 | 2 | 1. Tells a later format |
| length | 6 | 2 | Of the whole record with its CRC, so that the CRC of a later format can be checked |
| sequence | 8 | 4 | Higher is newer, and 0 follows the highest number |
| chosen | 12 | 1 | The slot the owner chose last, 0 or 1 |
| mode | 13 | 1 | 0 is Remember, 1 is Always ask |
| failed starts | 14 | 1 | How often the chosen slot was started without confirming |
| layout changed | 15 | 1 | Set by the bootloader, cleared by the menu app |
| otadata seen | 16 | 2 x 4 | The sequence numbers of otadata as last seen, to notice an update |
| identity of slot 0, slot 1 | 24, 120 | 2 x 96 | For each slot: the name (32), the version (32) and the SHA-256 (32) from the image as installed or as last seen |
| crc | 216 | 4 | CRC-32 over all bytes before it |

**Which sector counts.** The valid one with the newer sequence. With equal numbers it is the first. A record with a right CRC but a slot or a mode that does not exist is not valid.

**Where a write goes.** Always to a sector that does not hold the newest valid record. So a write that is cut never costs the record that counts.

**A record of a later version** has the right magic, a higher version, and a right CRC over its length. Anything else with a high version number is damaged. Its fields are not read, and the answer says that it is there: alone, or beside a record of ours, whose choice may then be old. The next write overwrites it, and the first sector if both hold one ([decision-5](../../backlog/decisions/Overwrite-the-record-of-a-later-version-when-a-choice-has-to-be-written.md)). This needs parts of two versions on one reader. The loader and the menu app read one format, so they are installed together or not at all, and a new version of the format is a change to both.

## Reader profile (`profiles/<model>.toml`)

Chip and revision range, flash size, the table as shipped, the table inkswitch writes, the boot menu gesture (pin, level, hold time), the display driver the menu app uses, and the model's USB id.

## Hosted image

Read, never stored apart from the kept copy: the ESP image header, the app description (name, version, build date), the size and the SHA-256.

## Backup (on the computer)

The flash as one file, with a small TOML file beside it: a format number, the length, the SHA-256, the chip's MD5 of the same range, the model, the chip and its revision, the MAC address, the date in UTC, and the version of esptool that compared it with the chip. The MAC address tells a backup of another reader. The program never shows it, and the text file is as private as the backup. It holds what the reader holds, saved networks included, and the installer says so.
