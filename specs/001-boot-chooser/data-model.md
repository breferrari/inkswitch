# Data model: Boot chooser

## Record (partition `iswrec`, two sectors)

Two copies, one per sector. The newer valid one counts, and a write goes to the other, so a cut write loses nothing.

| Field | Meaning |
|---|---|
| magic, version | Tells a record from erased flash and from a later format |
| sequence | Higher is newer |
| chosen | The slot the owner chose last |
| mode | Remember, or Always ask |
| identity of slot 0, slot 1 | For each slot: the name, the version and the SHA-256 from the image as installed or as last seen |
| otadata seen | The sequence numbers of otadata as last seen, to notice an update |
| failed starts | How often the chosen slot was started without confirming |
| layout changed | Set by the bootloader, cleared by the chooser app |
| crc | Over all fields |

## Reader profile (`profiles/<model>.toml`)

Chip and revision range, flash size, the table as shipped, the table inkswitch writes, the chooser gesture (pin, level, hold time), the display driver the chooser app uses, and the model's USB id.

## Hosted image

Read, never stored apart from the kept copy: the ESP image header, the app description (name, version, build date), the size and the SHA-256.

## Backup (on the computer)

The flash as one file, with a small text file beside it: the SHA-256, the chip's MD5 of the same range, the chip, the MAC address, the date, and the tool's version. It holds what the reader holds, saved networks included, and the installer says so.
