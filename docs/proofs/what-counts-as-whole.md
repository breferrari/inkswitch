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
- **The chip's revision.** The loader also refuses an image for another revision. The installer asks that of a new image only, and not of a firmware that is on the reader: the loader passes over the highest revision if a fuse says so, and the installer does not read that fuse.
- **The revision of the fuse block.** The loader asks for it too (`bootloader_common_check_efuse_blk_validity()`), and the installer does not. CrossPoint 2.1.0 and HA Paper 0.3.1 ask for 0 to 1.99, read from their images. Look at it first on a new reader model.
- **The addresses of the segments.** The loader checks them, and the installer does not.
- **A debugger on the chip.** Then the loader checks neither the checksum nor the hash.
- **The menu app.** It reads the header and the segments, not the whole image. ESP-IDF checks the image when the owner chooses it.
