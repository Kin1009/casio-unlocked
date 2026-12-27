# Handoff: the 875 on OS 02.20, on top of Casio Unlocked 2.0.2

27 Dec 2026. Branch `os220-875-v2`. Work in progress, not ready for a pull request. Delete this file before one.
Read AGENTS.md first: its rules hold here, above all the ones that keep calculators alive.

## State

- Merged with upstream 2.0.2 (5d175ac).
- `--features storage-875`: model 875 on OS 02.20 gets the jailbreak with 15 MB storage, restore, and erase and restore.
- macOS: root through the system's password window, a lock so only one copy writes, no sleep during a write.
- `CGEACT.CGP` (eActivity's own part file) is no longer taken for a stray CG100+ part.
- `tools/make-220-875.py` makes the 875's 02.20 images from the 876 ones in a real payload.

## Checked

- Compiles on macOS with `storage-875` (quick profile), 3 warnings.
- 15 MB on OS 02.20 was flashed on one real 875 with a build from before this merge.
- The merged code has not been run on a calculator.

## Not finished

- Self-test of the merged code (macOS, quick profile, `storage-875`) FAILED: 9 cases, the rest passed.
  - "os-2.20-cu-875.bin" and "os-2.20-stock-875.bin", "= the 876 image but model ID 875": the Mac's local payload
    patches also change the start-up part below 0x20000, which the installer never writes. Remake them on the Mac
    from images made without START (`tools/make-220-875.py`).
  - Six "875:" cases, causes not found yet: "jailbreak cut off, pressed again", "restore cut off, pressed again",
    "Get CG100+ with no OS on it", "15 MB storage from another build: refused" (twice) and "... with no OS: gets an
    OS, storage not blanked". Either the tests are upstream's for a build without `storage-875`, or the code is
    wrong. Settle which before touching a calculator with this code, and never loosen a check to make one pass.
  - "cg100+: a newer list wins over the app's, and still knows the app's version": cause not found yet.
- No full release build, clippy, build without the feature, Linux build or Windows build since the merge.
- Not tested on a calculator: Exam Mode refusal, and erase and restore, both on 02.20.

## Next steps

1. Linux: release build and clippy, with and without `storage-875`. Cross-build for Windows. Fix what is new.
2. Warnings on macOS: `run_helper` (src/device.rs) and `REOPEN_WITHIN` (src/proto.rs) are unused there; `cfg` them.
3. Self-test case: updating CG100+ must never list `CGEACT.CGP` in `plan(...).remove`.
4. Apps list: CG100+ installs `CGOS.g3a` with every `.CGP` part; eActivity installs `EACT.g3a` with `CGEACT.CGP`.
   Check room on the calculator for all the files before copying. Needs self-test cases.
5. With the real payload: finish `selftest`, and look at every changed screen.
6. Before any pull request: fetch upstream again and look for newer commits.

## Build on Linux from a clean clone

    sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev libfontconfig-dev \
      libfreetype-dev libx11-xcb-dev libxcb1-dev
    tools/stub-payload.sh
    cargo build --release
    cargo build --release --features storage-875
    cargo clippy --release

`target/release/casio-unlocked selftest` needs the real payload, so with the stub it can't be run.

## Not in this repo, on purpose

`payload/` with CASIO's OS images, the flasher, the menu and the apps; calculator dumps; the emulator's test data; the
built CG100+ and eActivity files. Never commit or upload them.

## Back on the Mac

The Mac's checkout already holds this branch and its `payload/`. `git fetch fork`, then
`git merge --ff-only fork/os220-875-v2`, and run the self-test there.
