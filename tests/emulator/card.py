"""Makes a small card for the emulator, with FAT16, FAT32 or exFAT on it, without any tool but Python."""
import struct

SECTOR, CARD_SECTORS, START = 512, 64 * 1024 * 2, 2048  # 64 MB, with one partition from 1 MB on
SECTORS = CARD_SECTORS - START
MADE = 0x21, 0x5821  # a time and a day


def short_checksum(short):
    checksum = 0
    for byte in short:
        checksum = ((checksum & 1) << 7 | checksum >> 1) + byte & 0xFF
    return checksum


class Clusters:
    """The clusters of a volume from number 2 on, and which one follows which."""

    def __init__(self, size, end):
        self.size, self.end, self.next, self.data = size, end, {}, {}

    def put(self, content, scattered=False):
        """Gives the first cluster. `scattered` takes the clusters of a file in another order than they lie in."""
        first, count = len(self.data) + 2, max(1, -(-len(content) // self.size))
        numbers = list(range(first, first + count))
        if scattered:
            numbers = numbers[::2] + numbers[1::2]
        for i, number in enumerate(numbers):
            self.data[number] = content[i * self.size:(i + 1) * self.size].ljust(self.size, b"\0")
            self.next[number] = numbers[i + 1] if i + 1 < count else self.end
        return numbers[0]

    def bytes(self):
        return b"".join(self.data[number] for number in sorted(self.data))

    def table(self, begins, width, sectors):
        rows = [*begins, *(self.next[number] for number in sorted(self.next))]
        return struct.pack(f"<{len(rows)}{width}", *rows).ljust(sectors * SECTOR, b"\0")


def entry(short, kind, cluster, size):
    return struct.pack("<11sBBBHHHHHHHI", short, kind, 0, 0, *MADE, MADE[1], cluster >> 16, *MADE, cluster & 0xFFFF, size)


def fat_entries(number, name, kind, cluster, size):
    """One file or folder in FAT: its long name, from the end, and then its short one."""
    short = f"FILE{number:<4}BIN".encode()
    text = name.encode("utf-16-le") + (b"\0\0" if len(name) % 13 else b"")
    parts = [text[i:i + 26].ljust(26, b"\xff") for i in range(0, len(text), 26)]
    out = b""
    for i, part in reversed(list(enumerate(parts, 1))):
        last = 0x40 if i == len(parts) else 0
        out += struct.pack("<B10sBBB12sH4s", i | last, part[:10], 0x0F, 0, short_checksum(short), part[10:22], 0, part[22:])
    return out + entry(short, kind, cluster, size)


def in_folders(files):
    """The files by their folder, one level deep. "" is the root."""
    folders = {"": {}}
    for path, content in files.items():
        folder, _, name = path.rpartition("/")
        folders.setdefault(folder, {})[name] = content
    return folders


def fat_folder(clusters, files, scattered, first=0):
    return b"".join(fat_entries(first + i, name, 0x20, clusters.put(content, scattered), len(content))
                    for i, (name, content) in enumerate(files.items()))


def fat_tree(clusters, files, scattered):
    """Everything but the root folder goes into clusters. Gives the root's entries."""
    folders = in_folders(files)
    root = fat_folder(clusters, folders.pop(""), scattered, 100)
    for i, (name, inside) in enumerate(folders.items()):
        rows = fat_folder(clusters, inside, scattered)
        at = len(clusters.data) + 2  # where the folder will be, as its own first entry says
        dots = entry(b".          ", 0x10, at, 0) + entry(b"..         ", 0x10, 0, 0)
        root += fat_entries(200 + i, name, 0x10, clusters.put(dots + rows), 0)
    return root


def fat16(files, scattered):
    per_cluster, reserved, fat_sectors, root_entries = 4, 4, 128, 512
    boot = b"\xeb\x3c\x90INKSWTCH" + struct.pack(
        "<HBHBHHBHHHIIBBBI11s8s", SECTOR, per_cluster, reserved, 2, root_entries, 0, 0xF8, fat_sectors, 63, 255, START,
        SECTORS, 0x80, 0, 0x29, 1, b"INKSWITCH  ", b"FAT16   ")
    clusters = Clusters(per_cluster * SECTOR, 0xFFFF)
    root = fat_tree(clusters, files, scattered)
    table = clusters.table((0xFFF8, 0xFFFF), "H", fat_sectors)
    return (boot.ljust(510, b"\0") + b"\x55\xaa" + bytes((reserved - 1) * SECTOR) + table * 2 +
            root.ljust(root_entries * 32, b"\0") + clusters.bytes())


def fat32(files, scattered):
    reserved, fat_sectors = 32, 1000
    clusters = Clusters(SECTOR, 0x0FFFFFFF)
    root = clusters.put(fat_tree(clusters, files, scattered))
    boot = b"\xeb\x58\x90INKSWTCH" + struct.pack(
        "<HBHBHHBHHHIIIHHIHH12xBBBI11s8s", SECTOR, 1, reserved, 2, 0, 0, 0xF8, 0, 63, 255, START, SECTORS, fat_sectors, 0, 0,
        root, 1, 6, 0x80, 0, 0x29, 1, b"INKSWITCH  ", b"FAT32   ")
    boot = boot.ljust(510, b"\0") + b"\x55\xaa"
    free = SECTORS - reserved - 2 * fat_sectors - len(clusters.data)
    info = (b"RRaA".ljust(484, b"\0") + b"rrAa" + struct.pack("<II", free, len(clusters.data) + 2)).ljust(510, b"\0") + b"\x55\xaa"
    first = (boot + info).ljust(6 * SECTOR, b"\0") + boot + info
    table = clusters.table((0x0FFFFFF8, 0x0FFFFFFF), "I", fat_sectors)
    return first.ljust(reserved * SECTOR, b"\0") + table * 2 + clusters.bytes()


def turned_sum(data, width, skip=()):
    """exFAT's checksums: turned right by one bit, and then the next byte is added."""
    total, top = 0, 1 << width - 1
    for i, byte in enumerate(data):
        if i not in skip:
            total = ((total & 1) * top + (total >> 1) + byte) & (1 << width) - 1
    return total


def exfat_entries(name, kind, cluster, size, together):
    """One file or folder in exFAT. `together` says that its clusters follow each other, and nobody looks into the table."""
    text = name.encode("utf-16-le")
    names = [text[i:i + 30].ljust(30, b"\0") for i in range(0, len(text), 30)]
    stream = struct.pack("<BBBBHHQIIQ", 0xC0, 3 if together else 1, 0, len(name),
                         turned_sum(name.upper().encode("utf-16-le"), 16), 0, size, 0, cluster, size)
    when = MADE[1] << 16 | MADE[0]
    file = struct.pack("<BBHHHIII12x", 0x85, 1 + len(names), 0, kind, 0, when, when, when)
    whole = file + stream + b"".join(b"\xc1\0" + part for part in names)
    return whole[:2] + struct.pack("<H", turned_sum(whole, 16, (2, 3))) + whole[4:]


def exfat(files, scattered):
    shift, fat_at, fat_sectors = 3, 24, 128
    heap = fat_at + fat_sectors
    clusters = Clusters(SECTOR << shift, 0xFFFFFFFF)
    count = SECTORS - heap >> shift
    # Large letters: as they are up to the small ones, those turned, and the rest as it is.
    upcase = struct.pack("<HH26H", 0xFFFF, 0x61, *range(0x41, 0x5B)) + struct.pack("<HH", 0xFFFF, 0x10000 - 0x7B)
    bitmap_at, upcase_at = clusters.put(bytes(-(-count // 8))), clusters.put(upcase)
    folders, root = in_folders(files), b""

    def rows(inside):
        return b"".join(exfat_entries(name, 0x20, clusters.put(content, scattered), len(content), not scattered)
                        for name, content in inside.items())

    root = rows(folders.pop(""))
    for name, inside in folders.items():
        content = rows(inside).ljust(clusters.size, b"\0")
        root += exfat_entries(name, 0x10, clusters.put(content), len(content), True)
    label = b"\x83\x09" + "INKSWITCH".encode("utf-16-le").ljust(30, b"\0")
    bitmap = struct.pack("<BB18xIQ", 0x81, 0, bitmap_at, -(-count // 8))
    table = struct.pack("<B3xI12xIQ", 0x82, turned_sum(upcase, 32), upcase_at, len(upcase))
    root_at = clusters.put(label + bitmap + table + root)
    used = len(clusters.data)
    clusters.data[bitmap_at] = ((1 << used) - 1).to_bytes(-(-count // 8), "little")[:clusters.size].ljust(clusters.size, b"\0")

    boot = b"\xeb\x76\x90EXFAT   " + bytes(53) + struct.pack(
        "<QQIIIIIIHHBBBBB7x", START, SECTORS, fat_at, fat_sectors, heap, count, root_at, 1, 0x100, 0, 9, shift, 1, 0x80,
        100 * used // count)
    boot = boot.ljust(510, b"\0") + b"\x55\xaa" + (bytes(510) + b"\x55\xaa") * 8 + bytes(2 * SECTOR)
    boot += struct.pack("<I", turned_sum(boot, 32, (106, 107, 112))) * (SECTOR // 4)
    return boot * 2 + clusters.table((0xFFFFFFF8, 0xFFFFFFFF), "I", fat_sectors) + clusters.bytes()


KINDS = {"FAT16": (0x06, fat16), "FAT32": (0x0C, fat32), "exFAT": (0x07, exfat)}


def image(files, kind="FAT16", scattered=False):
    """A card with an MBR and one partition that holds these files, each in the root or in one folder below it. It checks no
    limits: a few files, none empty."""
    number, volume = KINDS[kind]
    partition = struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", number, b"\xfe\xff\xff", START, SECTORS)
    mbr = bytes(446) + partition.ljust(64, b"\0") + b"\x55\xaa"
    return (mbr.ljust(START * SECTOR, b"\0") + volume(files, scattered)).ljust(CARD_SECTORS * SECTOR, b"\0")
