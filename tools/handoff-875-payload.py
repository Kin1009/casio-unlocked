#!/usr/bin/env python3
"""One time, on the computer with the real payload/: brings it up to what this branch expects. Delete with HANDOFF.md.

  python3 -I tools/handoff-875-payload.py [EACT_DIR]     EACT_DIR: the folder with EACT.g3a and CGEACT.CGP of one build

- the 875's 02.20 images become the 876's with an 875's ID (the old patches also changed the start-up part);
- the 15 MB one has to be the flashed one (30e0a467...) from 0x20000 on. That hash goes into src/selftest.rs;
- eActivity's two files go in. Never touches a calculator. The old payload/ is copied to target/payload-before first."""
import hashlib, os, re, shutil, struct, subprocess, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
P = os.path.join(ROOT, "payload")
FLASHED = "30e0a46786192473cb77646c8ff38b6130eb958bfa9c51293ba0cda1b877c6d9"
SIZE, OS, ID = 0xB60000, 0x20000, 0xB5FE80
sha = lambda b: hashlib.sha256(b).hexdigest()


def table(n):
    with open(f"{P}/{n}") as f:
        return {k: v for v, k in (line.rstrip("\n").split("  ", 1) for line in f if line.strip())}


def unpack(n):
    return subprocess.run(["zstd", "-dcq", "--long=25", f"{P}/{n}.zst"], capture_output=True, check=True).stdout


def patched(b, q):
    b, o = bytearray(b), 4
    assert q[:4] == b"CUP1"
    while o < len(q):
        a, l = struct.unpack_from(">II", q, o)
        b[a : a + l] = q[o + 8 : o + 8 + l]
        o += 8 + l
    return bytes(b)


sums, sizes = table("SHA256SUMS"), table("SIZES")
new = {}  # what payload/ gets


def put(name, data):
    new[name] = data
    sums[name], sizes[name] = sha(data), str(len(data))


cu = unpack("os-pair.bin")[:SIZE]
stock, big = (patched(cu, unpack(f"os-2.20-{n}-876{s}.bin.patch")) for n, s in (("stock", ""), ("cu", "-storage")))
for n, b in (("os-2.20-cu-876.bin", cu), ("os-2.20-stock-876.bin", stock), ("os-2.20-cu-876-storage.bin", big)):
    assert sha(b) == sums[n], f"{n} isn't the one in SHA256SUMS"
as875 = lambda b: b[:ID] + b"875\0\0U" + b[ID + 6 :]
OLD = "os-2.20-cu-875-storage.bin.patch"
if not os.path.exists(f"{P}/{OLD}.zst"):
    sys.exit("payload/ has no 15 MB patch for the 875 any more: this has been run already")
flashed = patched(cu, unpack(OLD))
if sha(flashed) != FLASHED:
    sys.exit(f"stopped, nothing changed: the 15 MB image here is {sha(flashed)}, not the one that was flashed")
if flashed[OS:] != as875(big)[OS:]:
    sys.exit("stopped, nothing changed: the image that was flashed isn't the 876's with an 875's ID")
put("os-2.20-cu-875.bin.patch", b"CUP1" + struct.pack(">II", ID, 6) + b"875\0\0U")
for n, b in (("os-2.20-cu-875.bin", cu), ("os-2.20-stock-875.bin", stock), ("os-2.20-cu-875-storage.bin", big)):
    sums[n] = sha(as875(b))
sums.pop(OLD, None), sizes.pop(OLD, None)
if len(sys.argv) > 1:
    g3a, cgp = (open(os.path.join(sys.argv[1], n), "rb").read() for n in ("EACT.g3a", "CGEACT.CGP"))
    if re.findall(rb"CGSET:([0-9a-f]{8})", g3a) != [cgp[16:24]]:
        sys.exit("stopped, nothing changed: EACT.g3a and CGEACT.CGP aren't of one build")
    put("EACT.g3a", g3a), put("CGEACT.CGP", cgp)
elif not os.path.exists(f"{P}/EACT.g3a.zst"):
    sys.exit("stopped, nothing changed: payload/ has no eActivity yet, so name the folder with its two files")

keep = os.path.join(ROOT, "target", "payload-before")
assert not os.path.exists(keep), f"{keep} is there already: move it away first"
shutil.copytree(P, keep)
for n, d in new.items():
    subprocess.run(["zstd", "-q", "-19", "-f", "-o", f"{P}/{n}.zst"], input=d, check=True)
os.remove(f"{P}/{OLD}.zst")
for n, t in (("SHA256SUMS", sums), ("SIZES", sizes)):
    with open(f"{P}/{n}", "w") as f:
        f.writelines(f"{v}  {k}\n" for k, v in t.items())
t = os.path.join(ROOT, "src", "selftest.rs")
s = open(t, encoding="utf-8").read()
s, n = re.subn(r'(const TESTED_875_220: &str = ")[^"]*"', lambda m: m[1] + sha(flashed[OS:]) + '"', s)
assert n == 1
open(t, "w", encoding="utf-8").write(s)
print("payload/ is ready, and src/selftest.rs has the hash", sha(flashed[OS:]))
