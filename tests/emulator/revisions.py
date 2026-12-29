"""The cases of common/testdata/revisions.txt: a chip with these revisions in its fuses, and an image that names its limits."""
import struct

from emulator import file_name
from flash import ROOT
from images import with_changes

# Where the words are in the emulator's file of fuses, which begins with the one at 0x6000702C.
BEGIN, MINOR, SYS_5, LIFTED, MAJOR = 0x2C, 0x50, 0x58, 0x40, 0x6C
LIFTS = {"none": 0, "chip": 1, "block": 2}
NO_LIMIT = {"chip-limits": "0 65535", "block-limits": "0 65535"}


def cases():
    found = {}
    for line in (ROOT / "common/testdata/revisions.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            key, value = line.split(" ", 1)
            if key == "case":
                case = found[value] = {}
            else:
                case[key] = value
    return found


def image(content, limits=NO_LIMIT):
    """The app with these limits: those of the chip are in its header, those of the fuse block behind two headers."""
    places = ("chip-limits", 15), ("block-limits", 32 + 176)
    return with_changes(content, *((at, struct.pack("<HH", *map(int, limits[key].split()))) for key, at in places))


def fuses(folder, name, case):
    """What the emulator is started with, so that its chip has the revisions of the case."""
    chip, block = int(case["chip"]), int(case["block"])
    words = {MINOR: (chip % 100 & 7) << 18 | block % 100 << 24, SYS_5: (chip % 100 >> 3) << 23 | chip // 100 << 24,
             LIFTED: LIFTS[case["lifted"]], MAJOR: block // 100}
    content = bytearray(1024)
    for at, word in words.items():
        content[at - BEGIN:at - BEGIN + 4] = struct.pack("<I", word)
    file = folder / f"{file_name(name)}.fuses"
    file.write_bytes(content)
    return ("-drive", f"file={file},if=none,format=raw,id=efuse", "-global", "driver=nvram.esp32s3.efuse,property=drive,value=efuse")
