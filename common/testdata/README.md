# Test data for every reader and writer of inkswitch's formats

`record-v1.bin` is one record of version 1, 252 bytes, made by a script of its own and not by the code it tests. It holds: sequence 0x01020304, chosen slot 1, the two unused bytes 0, layout changed, otadata 7 and 8. Slot 0 is `first-firmware`, version `1.2.3`, SHA-256 bytes 0x00 to 0x1F. Slot 1 has a name of 32 times `a` and a version of 32 times `v`, both without a closing zero, and SHA-256 bytes 0x80 to 0x9F. The name of the displaced firmware is 32 times `d`.

`record-v1-with-hash.bin` is the same record with the hash of the displaced firmware behind it, 288 bytes, made in the same way: SHA-256 bytes 0x40 to 0x5F, and a CRC-32 over the record's CRC and them.

`images.txt` and `tables.txt` hold cases for app images and partition tables, each with the answer that a reader of the format has to give. Only the installer reads tables, so only its tests use that file. Their first lines say how to read them. They hold a few hundred bytes of three released firmwares, with the source and the licence above each, and no whole image.

`whole.txt` describes images that a loader starts or refuses. It holds no bytes: the installer's tests, those of the shared C code, `tests/emulator/run.py` and `tests/emulator/back.py` make the images themselves. `revisions.txt` does the same for the revisions of the chip and of its fuse block that an image names. The installer, the menu app's check of a file on the card and the real loader have to agree.

`versions.txt` holds images by the few texts in them, with the version that the boot menu and the installer have to show.

`backup-of-the-page.toml` is a description as the page writes it beside a backup. Its address and its hashes are made up, and there is no backup to it.
