"""Makes a small card for the emulator with a book on it, without any tool but Python."""
import io
import struct
import zipfile

SECTOR, CARD_SECTORS, START = 512, 64 * 1024 * 2, 2048  # 64 MB, with one partition from 1 MB on
PER_CLUSTER, FAT_SECTORS, ROOT_ENTRIES, RESERVED = 4, 128, 512, 4


def book(title, pages):
    """An EPUB with a chapter for each page. A number on each line says which page a picture shows."""
    names = [f"c{i}.xhtml" for i in range(pages)]
    items = "".join(f'<item id="c{i}" href="{n}" media-type="application/xhtml+xml"/>' for i, n in enumerate(names))
    spine = "".join(f'<itemref idref="c{i}"/>' for i in range(pages))
    points = "".join(f'<navPoint id="n{i}" playOrder="{i + 1}"><navLabel><text>Page {i + 1}</text></navLabel>'
                     f'<content src="{n}"/></navPoint>' for i, n in enumerate(names))
    head = '<?xml version="1.0" encoding="UTF-8"?>'
    files = {
        "META-INF/container.xml": f'{head}<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">'
        '<rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
        "book.opf": f'{head}<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id">'
        '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
        f'<dc:title>{title}</dc:title><dc:language>en</dc:language><dc:identifier id="id">{title}</dc:identifier>'
        '<dc:creator>inkswitch</dc:creator></metadata><manifest>'
        f'<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>{items}</manifest>'
        f'<spine toc="ncx">{spine}</spine></package>',
        "toc.ncx": f'{head}<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head/>'
        f'<docTitle><text>{title}</text></docTitle><navMap>{points}</navMap></ncx>',
    }
    for i, name in enumerate(names):
        lines = "".join(f"<p>Page {i + 1}, line {line}</p>" for line in range(1, 9))
        files[name] = (f'{head}<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Page {i + 1}</title></head>'
                       f"<body>{lines}</body></html>")
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as archive:
        archive.writestr("mimetype", "application/epub+zip", zipfile.ZIP_STORED)
        for name, text in files.items():
            archive.writestr(name, text, zipfile.ZIP_DEFLATED)
    return out.getvalue()


def entries(number, name, cluster, size):
    """The entries of one file in the root folder: its long name, from the end, and then its short one."""
    short = f"FILE{number:<4}BIN".encode()
    checksum = 0
    for byte in short:
        checksum = ((checksum & 1) << 7 | checksum >> 1) + byte & 0xFF
    text = name.encode("utf-16-le") + (b"\0\0" if len(name) % 13 else b"")
    parts = [text[i:i + 26].ljust(26, b"\xff") for i in range(0, len(text), 26)]
    out = b""
    for i, part in reversed(list(enumerate(parts, 1))):
        last = 0x40 if i == len(parts) else 0
        out += struct.pack("<B10sBBB12sH4s", i | last, part[:10], 0x0F, 0, checksum, part[10:22], 0, part[22:])
    return out + struct.pack("<11sBBBHHHHHHHI", short, 0x20, 0, 0, 0, 0x21, 0x21, 0, 0, 0x21, cluster, size)


def image(files):
    """A card with an MBR and one FAT16 partition that holds these files. It checks no limits: a few small files, none empty."""
    size = CARD_SECTORS - START
    boot = b"\xeb\x3c\x90INKSWTCH" + struct.pack(
        "<HBHBHHBHHHIIBBBI11s8s", SECTOR, PER_CLUSTER, RESERVED, 2, ROOT_ENTRIES, 0, 0xF8, FAT_SECTORS, 63, 255, START,
        size, 0x80, 0, 0x29, 1, b"INKSWITCH  ", b"FAT16   ")
    fat, root, data = [0xFFF8, 0xFFFF], b"", b""
    for number, (name, content) in enumerate(files.items()):
        first, cluster = len(fat), PER_CLUSTER * SECTOR
        count = -(-len(content) // cluster)
        fat += [*range(first + 1, first + count), 0xFFFF]
        root += entries(number, name, first, len(content))
        data += content.ljust(count * cluster, b"\0")
    table = struct.pack(f"<{len(fat)}H", *fat).ljust(FAT_SECTORS * SECTOR, b"\0")
    volume = boot.ljust(510, b"\0") + b"\x55\xaa" + bytes((RESERVED - 1) * SECTOR) + table * 2
    volume += root.ljust(ROOT_ENTRIES * 32, b"\0") + data
    partition = struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", 0x06, b"\xfe\xff\xff", START, size)
    mbr = bytes(446) + partition.ljust(64, b"\0") + b"\x55\xaa"
    return (mbr.ljust(START * SECTOR, b"\0") + volume).ljust(CARD_SECTORS * SECTOR, b"\0")
