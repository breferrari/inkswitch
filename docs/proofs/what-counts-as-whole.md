# What counts as a whole firmware

Task ISW-45, done on 2026-12-28. The installer and inkswitch's loader were given the same ten kinds of image, and gave the same answer to each. No reader was used.

`add`, `install` and `remove` ask whether a firmware is whole before they keep it. If they say yes and the loader says no, the owner keeps a firmware that does not start. If they say no and the loader says yes, they may write over a firmware that works.

## What was tried

[`common/testdata/whole.txt`](../../common/testdata/whole.txt) describes each kind of image. `installer/core/tests/whole.rs` makes them from a made image, and gives them to the plans of all three commands. `tests/emulator/run.py` makes them from a real app and puts them into the chosen slot of the emulated reader, with no menu app, so that the loader alone decides.

| Image | Installer and loader | What the loader's log says |
| --- | --- | --- |
| As esptool makes it | whole | |
| The hash is wrong | not whole | Image hash failed |
| The hash fits, the checksum does not | not whole | Checksum failed |
| The header's byte for the hash is 2, and the hash fits | whole | |
| The same, and the hash is wrong | not whole | Image hash failed |
| No hash, the checksum fits | whole | |
| No hash, the checksum is wrong | not whole | Checksum failed |
| For another chip | not whole | mismatch chip ID |
| No hash, as long as its slot | whole | |
| The same, and the header's byte says that a hash follows | not whole | Image length doesn't fit in partition length |

Before this task the installer called the third and the seventh whole. It took the fourth and the fifth for images without a hash, and the last one for whole.

## If the installer is wrong

What each command does with an image that is not whole:

- `add` may write over it, and does so without `--slot` if the other firmware is whole.
- `install` does not keep it, may write over it, and says so before the yes. If no other is whole, it refuses.
- `remove` refuses to keep it.

All three want a full backup first that was compared with the chip. So a firmware that was wrongly called damaged has to be brought back from the backup, and is not lost.

## What was not shown

- **The loader that a reader is sold with.** Before an install the firmwares run under that one, and it comes from another version of ESP-IDF. Whether it has the same rules was not tried.
- **The revisions, for a firmware that is on the reader already.** The installer asks for them only of a firmware that is new to it: with `add`, and with `restore --other-reader`. See below.
- **The addresses of the segments.** The loader checks them, and the installer does not.
- **A debugger on the chip.** Then the loader checks neither the checksum nor the hash.
- **The menu app.** It reads the header and the segments, not the whole image. ESP-IDF checks the image when the owner chooses it.

## Which revisions of the chip

ISW-67, on 2026-12-29. An image may name the lowest and the highest revision of the chip, and of the chip's fuse block. The loader starts no other. CrossPoint 2.1.0, CrossInk 2.1.0 and HA Paper 0.3.1 name 1.99 as the highest of the fuse block, read from their files. A fuse for each of the two says that the highest no longer counts.

[`common/testdata/revisions.txt`](../../common/testdata/revisions.txt) has 13 cases. Three programs gave the same answer to each:

- **The loader,** started by `tests/emulator/run.py` on an emulated chip whose fuses were set to the case.
- **The installer's rule,** in `installer/core/tests/revisions.rs`, for an image that is added and for the backup of another reader.
- **The menu app** that puts a firmware back, on the same emulated chip, with `tests/emulator/put_back.py`.

The scripts set the fuses from a table of their own, `tests/emulator/revisions.py`, and the installer has the places in `chip.rs`. Two things hold those to what ESP-IDF reads. The real loader gave the right answer on each chip that the scripts made. And `add` ran through the real esptool on nine of the same chips: the seven that are refused, and the two that a fuse lets through: `tests/emulator/chip.py --only by_revision`.

The installer reads three fuse words for it. It keeps the revisions alone, and shows none of the words. They have other values of the chip in them, and esptool prints them whole, so what esptool said to these reads is not kept either. If one cannot be read, `add` and `restore --other-reader` refuse, and `check` and a plain `restore` go on.

Not shown: a real reader with another fuse block than the one we have.
