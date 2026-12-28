# Test data for every reader and writer of inkswitch's formats

`record-v1.bin` is one record of version 1, 252 bytes, made by a script of its own and not by the code it tests. It holds: sequence 0x01020304, chosen slot 1, the two unused bytes 0, layout changed, otadata 7 and 8. Slot 0 is `first-firmware`, version `1.2.3`, SHA-256 bytes 0x00 to 0x1F. Slot 1 has a name of 32 times `a` and a version of 32 times `v`, both without a closing zero, and SHA-256 bytes 0x80 to 0x9F. The name of the displaced firmware is 32 times `d`.

`images.txt` and `tables.txt` hold cases for app images and partition tables, each with the answer that a reader of the format has to give. Only the installer reads tables, so only its tests use that file. Their first lines say how to read them. They hold a few hundred bytes of three released firmwares, with the source and the licence above each, and no whole image.

`whole.txt` describes images that a loader starts or refuses. It holds no bytes: the installer's tests and `tests/emulator/run.py` each make the images themselves, and the real loader has to agree with the installer.
