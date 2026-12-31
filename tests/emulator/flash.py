"""Makes whole flash images for the emulator, and reads them back. The other scripts here use it."""
import csv
import hashlib
import pathlib
import struct
import sys
import zlib

import built

ROOT = pathlib.Path(__file__).resolve().parents[2]
FLASH_BYTES = 16 * 1024 * 1024
# The readers that the scripts take: the machine of the emulator, the folder in profiles/, and what the builds of its menu app are in.
READERS = {"x4pro": ("xteink-x4-pro", "menu/build"), "x4c": ("xteink-x4c", "menu/build/xteink-x4c")}
BUILT = {
    "loader": ROOT / "bootloader/build/bootloader/bootloader.bin",
    "table": ROOT / "bootloader/build/partition_table/partition-table.bin",
    "one": ROOT / "tests/emulator/app/build/one/isw_test_one.bin",
    "menu for x4c": ROOT / "menu/build/x4c/inkswitch_menu.bin",
    "two": ROOT / "tests/emulator/app/build/two/isw_test_two.bin",
}

# One record for every reader of the format, and the same one as a later version would write it: longer, with a right CRC.
RECORD = (ROOT / "common/testdata/record-v1.bin").read_bytes()
LATER = RECORD[:4] + struct.pack("<HH", 2, 300) + RECORD[8:248] + bytes(48)
LATER += struct.pack("<I", zlib.crc32(LATER))


def offsets():
    rows = csv.reader(line for line in (PROFILE / "partitions.csv").read_text().splitlines() if line and not line.startswith("#"))
    return {row[0].strip(): (int(row[3], 0), int(row[4], 0)) for row in rows}


# States of an entry in otadata, from ESP-IDF's esp_flash_partitions.h.
NEW, PENDING, VALID, INVALID, ABORTED, UNDEFINED = 0, 1, 2, 3, 4, 0xFFFFFFFF


def entry(sequence, state=UNDEFINED):
    """ESP-IDF starts slot (sequence - 1) modulo the number of slots. CrossPoint 2.1.0 writes its own, and with NEW as the
    state they are these same bytes: src/network/OtaBootSwitch.cpp."""
    sequence = struct.pack("<I", sequence)
    return sequence + b"\xff" * 20 + struct.pack("<II", state, zlib.crc32(sequence, 0xFFFFFFFF))


def otadata(slot):
    """`slot` is None, a slot, or a slot and the state of the update that the other one has just written into it. Bytes are
    taken as they are."""
    if slot is None:
        return b""
    if isinstance(slot, bytes):
        return slot
    if isinstance(slot, int):
        return entry(slot + 1)
    slot, state = slot
    return entry(slot + 2).ljust(0x1000, b"\xff") + entry(slot + 3, state)


def with_md5(entries):
    return entries + b"\xeb\xeb" + b"\xff" * 14 + hashlib.md5(entries).digest()


def table(partitions):
    """A table from type, subtype, offset, size and name of each partition."""
    return with_md5(b"".join(b"\xaa\x50" + struct.pack("<BBII16sI", kind, subtype, offset, size, name.encode(), 0)
                             for kind, subtype, offset, size, name in partitions))


def table_without(gone):
    """The table that was built, without some partitions, and with the right MD5 behind it."""
    built = BUILT["table"].read_bytes()
    entries = [built[i:i + 32] for i in range(0, len(built), 32) if built[i:i + 2] == b"\xaa\x50"]
    return with_md5(b"".join(e for e in entries if e[12:28].rstrip(b"\0").decode() not in gone))


def image(slot, slots, damaged, record=(), gone=(), menu="menu", orders="restart sleep done"):
    """In `slots` is the name of what was built, the bytes themselves, or None. `menu` is one of the first two."""
    flash, at = bytearray(b"\xff" * FLASH_BYTES), offsets()

    def put(offset, size, data):
        if len(data) > size:
            sys.exit(f"{len(data)} bytes do not fit into {size} at {offset:#x}")
        flash[offset:offset + len(data)] = data

    put(0x0, 0x8000, BUILT["loader"].read_bytes())
    put(0x8000, 0x1000, table_without(gone))
    put(*at["otadata"], otadata(slot))
    put(*at["menu"], menu if isinstance(menu, bytes) else BUILT[menu].read_bytes())
    put(*at["coredump"], orders.encode() + b"\0")
    for i, app in enumerate(slots):
        if app:
            put(*at[f"app{i}"], app if isinstance(app, bytes) else BUILT[app].read_bytes())
    for i, sector in enumerate(record):
        put(at["iswrec"][0] + i * 0x1000, 0x1000, sector)
    for part in damaged:
        flash[at[part][0] + 0x10000] ^= 0x01
    return bytes(flash)


def identity(name, version, app):
    """As the installer records it. An image carries its SHA-256 at its end."""
    return name.encode().ljust(32, b"\0") + version.encode().ljust(32, b"\0") + (
        BUILT[app].read_bytes()[-32:] if app else bytes(32))


def record(chosen, first, second, told=(0xFFFFFFFF, 0xFFFFFFFF), missing=""):
    """`told` is what it keeps of the two entries of otadata: the sequence of an undone update that is no news. `missing` is the
    firmware that was overwritten, as version 1 has it: without its hash."""
    body = b"ISWR" + struct.pack("<HHIBBBBII", 1, 252, 1, chosen, 0, 0, bool(missing), *told) + identity(*first) + identity(*second)
    body += missing.encode().ljust(32, b"\0")
    return body + struct.pack("<I", zlib.crc32(body))


def records(content):
    """The whole ones in the two sectors, without what is behind them."""
    for at in (offsets()["iswrec"][0] + i * 0x1000 for i in (0, 1)):
        it = content[at:at + 252]
        if it[:4] == b"ISWR" and struct.unpack("<I", it[-4:])[0] == zlib.crc32(it[:-4]):
            yield it


def described(app):
    """The version in the image's app description."""
    return BUILT[app].read_bytes()[48:80].split(b"\0")[0].decode()


def changed(before, after):
    """The parts of the flash that are not the same."""
    parts = {"loader": (0, 0x8000), "table": (0x8000, 0x1000), **offsets()}
    return [part for part, (at, size) in parts.items() if before[at:at + size] != after[at:at + size]]


APP = "idf.py -C tests/emulator/app -B tests/emulator/app/build/{0} -DISW_APP_NAME={0} build"
HANGS = "-DISW_BOARD=$PWD/tests/emulator/hangs.h"
# The builds of the menu app: what the folder of each is called behind that of the reader, and what it is built with.
MENUS = {
    "menu": ("", ""),
    "menu whose panel hangs": ("hangs", HANGS),
    "menu with the card": ("card", "-DISW_CARD_TRIAL=1"),
    "menu that puts back": ("back", "-DISW_PUT_BACK=1"),
    "menu that puts back, and hangs": ("backhangs", f"-DISW_PUT_BACK=1 {HANGS}"),
}
BUILD = {
    "loader": "idf.py -C bootloader bootloader",
    "table": "idf.py -C bootloader bootloader partition-table",
    "one": APP.format("one"),
    "two": APP.format("two"),
    "menu for x4c": "idf.py -C menu -B menu/build/x4c -DISW_BOARD=$PWD/tests/emulator/x4c.h app",
}


def menu_of(reader, name):
    """Where this build of the menu app is, and how it is made."""
    (profile, folder), (more, how) = READERS[reader], MENUS[name]
    folder += f"/{more}" * bool(more)
    words = ["idf.py -C menu"] + [f"-B {folder}"] * (folder != "menu/build") + [f"-DISW_READER={profile}"] * (reader != "x4pro")
    return ROOT / folder / "inkswitch_menu.bin", " ".join([*words, *[how] * bool(how), "app"])


def use(reader):
    """The reader that is emulated from now on, by the name of its machine."""
    global MACHINE, PROFILE, HAS_TOUCH
    MACHINE, PROFILE = reader, ROOT / "profiles" / READERS[reader][0]
    HAS_TOUCH = "ISW_TOUCH_CHIP none" not in (PROFILE / "touch.cmake").read_text()
    for name in MENUS:
        BUILT[name], BUILD[name] = menu_of(reader, name)


def parsed(args):
    """The options of a script, which gets one for the reader."""
    args.add_argument("--reader", choices=READERS, default=MACHINE, help="the reader to emulate")
    args = args.parse_args()
    use(args.reader)
    return args


use("x4pro")


def need(*names):
    """Stops if one of the images is not built from this tree as it is now, and says what the others are."""
    idf = built.wanted_idf(ROOT)
    if stale := [(n, why) for n in names if (why := built.why_not(BUILT[n], ROOT, idf))]:
        for name, why in stale:
            print(f"The {name} in {BUILT[name].relative_to(ROOT)}: {why}.\n    {BUILD.get(name, 'See --help.')}", file=sys.stderr)
        sys.exit("Build these first, in an ESP-IDF shell, from the root. If a folder is refused again, remove it and build anew.")
    print(built.line({n: BUILT[n] for n in names}, ROOT), flush=True)
