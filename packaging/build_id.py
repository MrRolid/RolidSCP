#!/usr/bin/env python3
"""Make the binary independent of the C toolchain of the build machine.

The C start files (crt1.o, crtbegin.o) put the version of gcc's package into
the `.comment` section (`GCC: (Ubuntu 11.4.0-1ubuntu1~22.04.4) 11.4.0`), and
the linker's build id is a hash of the whole file: two runners of the same
image name with gcc packages one update apart gave different packages
(found by the reproducible job of 0.9.3). The `.comment` section is removed
(objcopy, before this script) and the build id is set again to the SHA-1 of
the file with the build id itself zeroed, so it still tells builds apart by
their content.

Usage: build_id.py <ELF file>   (changed in place)
"""
import hashlib
import struct
import sys


def build_id_desc(data: bytes) -> tuple[int, int]:
    """Offset and size of the build id bytes (the note's description)."""
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise SystemExit("not a 64-bit little-endian ELF file")
    shoff, = struct.unpack_from("<Q", data, 0x28)
    shentsize, shnum = struct.unpack_from("<HH", data, 0x3A)
    for i in range(shnum):
        sh = shoff + i * shentsize
        sh_type, = struct.unpack_from("<I", data, sh + 4)
        offset, size = struct.unpack_from("<QQ", data, sh + 0x18)
        if sh_type != 7:  # SHT_NOTE
            continue
        pos, end = offset, offset + size
        while pos + 12 <= end:
            namesz, descsz, ntype = struct.unpack_from("<III", data, pos)
            name = data[pos + 12:pos + 12 + namesz]
            desc = pos + 12 + ((namesz + 3) & ~3)
            if ntype == 3 and name == b"GNU\0":  # NT_GNU_BUILD_ID
                return desc, descsz
            pos = desc + ((descsz + 3) & ~3)
    raise SystemExit("no build id")


def section_names(data: bytes) -> list[str]:
    shoff, = struct.unpack_from("<Q", data, 0x28)
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", data, 0x3A)
    stroff, = struct.unpack_from("<Q", data, shoff + shstrndx * shentsize + 0x18)
    names = []
    for i in range(shnum):
        n, = struct.unpack_from("<I", data, shoff + i * shentsize)
        start = stroff + n
        names.append(data[start:data.index(b"\0", start)].decode())
    return names


def main() -> None:
    path = sys.argv[1]
    data = bytearray(open(path, "rb").read())
    if ".comment" in section_names(bytes(data)):
        raise SystemExit("the .comment section is still there (objcopy --remove-section=.comment first)")
    off, size = build_id_desc(bytes(data))
    data[off:off + size] = bytes(size)
    digest = hashlib.sha1(data).digest()
    data[off:off + size] = (digest * (size // len(digest) + 1))[:size]
    with open(path, "r+b") as f:
        f.write(data)


if __name__ == "__main__":
    main()
