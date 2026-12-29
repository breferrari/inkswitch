"""Makes the images of common/testdata/whole.txt from a real app, for the loader to start or to refuse."""
import hashlib
import struct

from flash import BUILT, ROOT, offsets


def cases():
    """Each case by its name: what to make, and whether it starts."""
    found = {}
    for line in (ROOT / "common/testdata/whole.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            key, value = line.split(" ", 1)
            if key == "case":
                case = found[value] = {}
            else:
                case[key] = value
    return found


def made(app, case, slot):
    """The app as this case has it, for a slot of the emulated reader."""
    image = bytearray(BUILT[app].read_bytes())
    at, segments = 24, []
    for _ in range(image[1]):
        length = struct.unpack("<I", image[at + 4:at + 8])[0]
        segments.append(bytes(image[at + 8:at + 8 + length]))
        at += 8 + length
    del image[at:]
    if case["length"] == "slot":
        # One more segment, which is loaded nowhere. The checksum's block is its last four bytes.
        fill = b"\xff" * (offsets()[slot][1] - 4 - at - 8)
        image[1] += 1
        image += struct.pack("<II", 0, len(fill)) + fill
        segments.append(fill)
    image[12:14] = struct.pack("<H", int(case["chip"]))
    image[23] = int(case["hash-byte"])
    checksum = 0xEF
    for byte in b"".join(segments):
        checksum ^= byte
    image += bytes(15 - len(image) % 16) + bytes([checksum ^ (case["checksum"] == "wrong")])
    if case["hash"] != "none":
        digest = bytearray(hashlib.sha256(image).digest())
        digest[0] ^= case["hash"] == "wrong"
        image += digest
    return bytes(image)


def with_changes(image, *changes):
    """Other bytes in an image, each as offset and bytes, with the right checksum and hash. Only the checksum of what is in a
    segment changes."""
    image = bytearray(image[:-32])
    for at, new in changes:
        for i, byte in enumerate(new):
            if at >= 32:
                image[-1] ^= image[at + i] ^ byte
            image[at + i] = byte
    return bytes(image) + hashlib.sha256(image).digest()
