#!/usr/bin/env python3
"""Makes the 875's OS 02.20 images from this payload's 876 ones: unlocked, unlocked with 15 MB storage, and stock.
Only the model marker differs. Makes files only; never talks to a calculator.
Usage: python3 -I make-220-875.py PAYLOAD_DIR OUT_DIR [START]   (the outputs contain CASIO's OS: never commit or share them)
The installer doesn't need these files: it makes its own (src/payload.rs, DERIVED), the same but for START.
START: a file whose first 128 KiB is a real 875's start-up part, only needed to run the images in an emulator. Never put an
image made with it in payload/. The installer never writes that part; without it, the 876 image's own bytes stay there."""
import hashlib, struct, subprocess, sys
P, OUT = sys.argv[1:3]
START = open(sys.argv[3], "rb").read() if len(sys.argv) > 3 else None
z = lambda f: subprocess.run(["zstd", "-dcq", f"{P}/{f}"], capture_output=True, check=True).stdout
sha = lambda b: hashlib.sha256(b).hexdigest()
sums = {l.split()[1]: l.split()[0] for l in open(P + "/SHA256SUMS")}
N = 11927552
A, OLD, NEW = 0xB5FE82, bytes.fromhex("360000aa"), bytes.fromhex("35000055")  # the model marker, outside CASIO's checksum


def good(b):
    return (sum(b[0x20000:0xB20000]) + sum(b[0xB5FEF0:0xB5FFF8]) + 0x0FF0) & 0xFFFFFFFF == struct.unpack_from(">I", b, 0xB5FFF8)[0]


def patched(b, f):
    b, q, o = bytearray(b), z(f), 4
    assert sha(q) == sums[f[:-4]] and q[:4] == b"CUP1"
    while o < len(q):
        a, l = struct.unpack_from(">II", q, o)
        b[a : a + l] = q[o + 8 : o + 8 + l]
        o += 8 + l
    return bytes(b)


cu = z("os-pair.bin.zst")[:N]
stock = patched(cu, "os-2.20-stock-876.bin.patch.zst")
big = patched(cu, "os-2.20-cu-876-storage.bin.patch.zst")
for b, n in ((cu, "os-2.20-cu-876.bin"), (stock, "os-2.20-stock-876.bin"), (big, "os-2.20-cu-876-storage.bin")):
    assert sha(b) == sums[n], n
for name, b in (("os-2.20-stock-875.bin", stock), ("os-2.20-cu-875.bin", cu), ("os-2.20-cu-875-storage.bin", big)):
    assert b[A : A + 4] == OLD and good(b)
    start = START[:0x1FFD0] + b"\xff" * 48 if START else b[:0x20000]
    b = start + b[0x20000:A] + NEW + b[A + 4 :]
    assert good(b) and len(b) == N
    open(f"{OUT}/{name}", "wb").write(b)
    print(name, "OS part", sha(b[0x20000:0xB60000]))
