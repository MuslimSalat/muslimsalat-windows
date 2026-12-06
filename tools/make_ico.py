"""Packs PNGs of several sizes into a Windows .ico (PNG entries, Vista and later)."""
import struct, sys

def main(out, paths):
    images = [open(p, "rb").read() for p in paths]
    head = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = b""
    for data in images:
        w, h = struct.unpack(">II", data[16:24])
        entries += struct.pack("<BBBBHHII", w % 256, h % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    open(out, "wb").write(head + entries + b"".join(images))

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
