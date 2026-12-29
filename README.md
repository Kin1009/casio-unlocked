# Casio Unlocked installer

[![Discord](https://img.shields.io/badge/Discord-Join%20Casio%20Unlocked-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/RHapgDBtj7)
[![Download](https://img.shields.io/badge/Download-casio.sayer.dev-ff1a08?style=for-the-badge)](https://casio.sayer.dev/)

**Help, bug reports and new apps: [join the Discord](https://discord.gg/RHapgDBtj7)**.

This is [Kin](https://github.com/Kin1009)'s fork of [Casio Unlocked](https://github.com/PointOfPressure/casio-unlocked). This branch, `upstream-2.0.4`, is the newest: upstream 2.0.4 with the changes below. [`main`](https://github.com/Kin1009/casio-unlocked/tree/main) has the first four on upstream 2.0.2.

## What this fork adds

- **Model 875 on OS 02.20: 15 MB of storage**, as on a model 876.
- **eActivity** in Games and apps, copied with its part file.
- **Science** in Games and apps: Vietnam's school science and maths, grades 9 to 12, in Vietnamese.
- **A macOS version** of the installer.
- **Erase and restore** (Mac) for a model 875 that says File System ERROR.
- **CG100+ builds without giac** can be packed, and CG100+'s part files may have hidden names (starting with ".").
- The self-test also runs on a Mac and with a made-up payload.

What has run where:

- 15 MB on a model 875 on 02.20 was installed on one real 875 on 27 December 2026, before these changes were put together as they are now.
- Erase and restore: the same steps worked on one real 875 with 02.00, in a separate tool. As part of this app they have only run on the self-test's mock calculator.
- In an emulator the installer's other apps start on a model 875 with OS 02.00 and 02.20 (Prizoop on 02.00 with the fix that is in this branch). That has not been tried on a real calculator.
- Kin's fork has no downloads of its own.

> **Don't flash a calculator with a build of this branch. It isn't ready.** It has not been run on a real calculator. One self-test case fails on purpose until the new model 875 OS image has been tried on one.
>
> The downloads below are the official Casio Unlocked. They don't have these changes.

The rest of this page describes the installer, with the changes in it.

The desktop app that jailbreaks the CASIO fx-CG100 / Graph Math+. Rust binaries for Windows 10/11 x64,
Linux x86_64 and macOS (the tested build is macOS x86_64), with a [GPUI](https://www.gpui.rs) window. It does this:

- **Get CG100+**: the first screen follows from what is plugged in (USB Flash mode), with one button. A calculator with
  nothing on it gets CASIO's OS with the add-in menu hook over CASIO's own OS Update protocol, 15 MB of storage instead
  of 4.7 MB (on 02.20; its files are copied to the computer first and put back after), and CG100+. Open the
  menu on the calculator with HOME, then TOOLS.
- **Update, add, repair CG100+**: in USB Flash mode, without writing the OS. The app reads a small list
  (`cgplus.json`: version, what's new, each file's size and SHA-256) from CG100+'s latest release and fetches only the
  files it doesn't have. Without internet it uses the CG100+ inside the app.
- **Choose parts**: which parts of CG100+ are on the calculator.
- **Games and apps**: copies them to a calculator that has the menu, without writing the OS. eActivity goes on with its
  part file `.CGEACT.CGP`; an update of CG100+ leaves that file alone.
- **Storage size**, **Restore stock OS** (CASIO's unmodified OS; files on the calculator stay) and **Rescue**.
- **Erase and restore** (Mac, model 875 on 02.00 or 02.20): for a calculator that starts but says File System ERROR, from
  OS Update mode. Erases every file, then writes CASIO's OS of the same version (`src/recover.rs`). It asks for ERASE to be typed.
  The same steps worked on one real 875 with 02.00 on 22 December 2026, in a separate tool; as part of this app they have only
  run on the selftest's mock calculator. It can't restore a calculator on its OS ERROR screen. Steps, checks and
  limits: `docs/ERASE-AND-RESTORE-875.md`.
- **Add files**: puts notes (.txt, .md), formula sheets (.md), tables (.csv), pictures (.png, .jpg, .bmp) and PDFs
  in CG100+'s Database > My files (USB Flash mode; also from the Apps step). CG100+ 1.0.3 reads its "My files" folder
  itself, so files go there as they are; only PDFs, pictures it can't read and pictures far bigger than its screen
  are converted on the computer (`src/myfiles.rs`). For a CG100+ from before 1.0.3 everything is converted into
  its \CUDB\ folder (`src/cudb.rs`; the format is `docs/cudb.md` in CG100+). Nothing is uploaded.

If a flash stops before anything is written (on Windows usually error 55, a calculator still settling on USB),
the app waits and tries again by itself, up to 3 more times. It never retries once the write has started.

**Supported:** model 876 on any OS version. Model 875 (the older screen) on CASIO's OS 02.00, 02.10 or 02.20 is
**experimental**: CG100+ runs on it, but expect bugs. On 02.20 it gets 15 MB of storage, as an 876 does: installed on one
real 875 on 27 December 2026. On 02.10 it gets 02.20 first and can have the 15 MB after that. On 02.00 the storage stays
4.7 MB. Other models and versions are refused before anything is written.

## Questions

**Is Casio Unlocked the same as MPM?**
No. Casio Unlocked has its own OS hook and its own add-in loader. It does not install, run or automate MPM. MPM (the Math+ Mod) is a separate project by Lephenixnoir with its own Windows installer. The loader file on the calculator is called mpm.bin only so that existing installs keep working.

**What is MPM 3?**
There is no MPM 3. As of December 2026 the MPM installer is version 1.0 (beta) and its menu is version 1.1. Casio Unlocked is not a version of MPM.

**Does it work on a model 876 (the newer display)?**
Yes. On a model 876 it writes CASIO's OS 02.20 with the add-in hook, whatever version the calculator had (02.00.0212, 02.10 or 02.20). MPM's own installer supports only model 875 on 02.00.0202 or 02.00.2202.

**How do I know which model I have?**
The app reads the model and the OS version before it writes anything, and stops if they aren't supported.

**Can I use mpm.bin from another site?**
No. Copying an mpm.bin from MPM's or KhiCAS's download page replaces the Casio Unlocked loader, and the add-ins it installed may stop starting. CG100+ on 15 MB storage already includes giac, the maths engine behind KhiCAS.

**Can I use it in an exam?**
No. Before an exam, use Restore stock OS to put CASIO's own OS back.

**Official downloads** (ready to run, with everything inside): https://casio.sayer.dev/

- Windows: https://casio.sayer.dev/dl/casio-unlocked-windows.zip
- Linux: https://casio.sayer.dev/dl/casio-unlocked-linux-x86_64.tar.xz

Each GitHub release here holds only `latest.json`, which the app reads on start to offer a newer version
(the builds themselves are on the site above).

Related repositories:

- [CG100+](https://github.com/PointOfPressure/cg100-plus): CASIO's OS rebuilt as an add-in, with exact answers
  and worked steps. The installer offers it first.
- [cg100-sdk](https://github.com/PointOfPressure/cg100-sdk): write your own add-ins, with a prebuilt toolchain.

## The payload is not in this repository

The app carries its files inside the binary, in `payload/`: CASIO's OS images (with and without the hook),
CASIO's flasher, the add-in menu, and the apps it offers (CG100+, CGDoom with the DOOM shareware WAD, Bad Apple
and others, each under its own authors' terms). None of that is ours to publish as source, so **`payload/` is
left out here**.

To compile without it (CI, code checks, pull requests), `tools/stub-payload.py` writes empty payload files. That
build can't flash or copy anything: every file fails its SHA-256 check.

For a working build, put the inputs under `ref/` at the paths `tools/pack-payload.sh` names (the OS images, the
flasher, `mpm.bin`, the `.g3a` apps and their data files) and run:

```sh
tools/pack-payload.sh      # writes payload/*.zst, payload/SHA256SUMS, payload/SIZES, payload/CGOS.info
```

How the images are made is public: the hook, the loader (`mpm.bin`) and `tools/make-os.py`, which patches a stock
OS 02.00 / 02.20 image, are in [cu-loader](https://github.com/PointOfPressure/cu-loader) and rebuild 1.0.2's
images byte for byte. `tools/make-storage-patch.py` here turns the 02.20 image into the 15 MB storage one.

The app checks every file it unpacks against `payload/SHA256SUMS` and refuses on any mismatch, and its
selftest checks each OS image's CASIO checksum, so a wrong file can't be written to a calculator.

## Building

Rust (edition 2024), plus on Linux the usual GPUI libraries (xkbcommon, wayland, vulkan, fontconfig,
freetype). The Windows exe cross-builds from Linux with mingw:

```sh
cargo build --release                                   # Linux
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --release --target x86_64-pc-windows-gnu  # Windows exe
target/release/casio-unlocked selftest                  # offline: mock calculator, no device needed
tools/make-dist.sh                                      # both builds, both selftests (wine), dist/
```

On macOS, build with the same `cargo build --release` command. The macOS binary uses
`rusb` and needs no kernel driver, but writing an OS needs root: press Get permission in the app, or start it with
`sudo`.

`vendor/gpui` is gpui 0.2.2 with two changes: its Windows shaders are compiled at run time (D3DCompile), so the
exe builds without fxc.exe, and on Linux its renderer makes a new window surface when the old one is lost.
`vendor/blade-graphics` is blade-graphics 0.7.1, changed to report a lost surface (ERROR_SURFACE_LOST_KHR, seen on
KDE Wayland) instead of panicking. `vendor/xattr` fixes a libc constant. Each keeps its own licence (Apache-2.0,
MIT). The changes are marked "Casio Unlocked patch".

Optional build-time settings (environment):

- `CU_LOG_HOOK`: a URL the app posts its log to after each step, so failures can be fixed. Unset: it sends
  nothing. Not in this repository.

At run time, `CU_NO_UPDATE=1` turns off the update check.

## Layout

`docs/REVERSE-ENGINEERING.md` records what the original CASIO installer does and which checked-in code
reproduces each part.

- `src/main.rs`: start-up, the `selftest` command, the root helper on Linux.
- `src/proto.rs`: CASIO's OS Update protocol (packets, sequence, a mock calculator for the selftest).
- `src/device.rs`, `src/job.rs`: the flash job and its retries; Linux runs it as root through pkexec, over SG_IO
  (`src/sg.rs`); Windows over SCSI pass-through (`src/spt.rs`); macOS directly over `rusb` (`src/mac.rs`).
- `src/payload.rs`: the packed files, their SHA-256 check, which OS image fits which model, the app list.
- `src/storage.rs`, `src/storage_win.rs`, `src/storage_mac.rs`, `src/apps.rs`: USB Flash mode: the drive, free space, copy, eject.
- `src/myfiles.rs`: Add files: which CG100+ is on the calculator, names it opens, files as they are or converted.
- `src/cudb.rs`: My files for CG100+ 1.0.0 to 1.0.2: everything converted into \CUDB\, its index merged.
- `src/layout.rs`, `src/files.rs`: the 15 MB storage: which layout the calculator has, the files saved and put back.
- `src/cgplus.rs`, `src/ui_plus.rs`: CG100+: its list, download and cache, parts, copy, repair, and the first screen.
- `src/usbfs.rs`: whether an add-in is open with the cable in.
- `src/update.rs`: the app's own update (`latest.json`, SHA-256 check, swap, restart).
- `src/selftest.rs`: every job against the mock calculator, plus the OS images' CASIO checksums.
- `src/ui.rs`: the window. `src/log.rs`: `casio-unlocked.log`. `src/calclog.rs`: the calculator's error log (CG100P.LOG), sent, then emptied.
- `tools/`: `make-dist.sh` (both builds and selftests), `pack-payload.sh`, `stub-payload.py`, `mkpatch.py` (the
  stock-OS patch), `make-storage-patch.py` (the 15 MB storage unlock), `release.sh`, `export-public.sh` (how this repo is made from the private tree).

## Contributing

Read `AGENTS.md` first. This repo is exported from a private tree that holds the payload, so pull requests are
ported over by hand: keep each one small and about one thing, and say what was run on a real calculator.

## Credits

- gint and the fxSDK by Lephenixnoir.
- giac by Bernard Parisse (GPL-3.0-or-later), in CG100+ on 15 MB storage.
- PDFs in My files are drawn with [hayro](https://github.com/LaurenzV/hayro) by Laurenz Stampfl (MIT/Apache-2.0).
- CGDoom by MPoupe and Lephenixnoir, from id Software's DOOM.
- Duet by Yatis and Lephenixnoir.
- Maverick Bird by Lephenixnoir, after Terry Cavanagh.
- Momento, Dumb Clicker Goto Edition and ProtoMine by KikooDX.
- Bad Apple!! by ZUN and Alstroemeria Records, video by Anira.
- [NESizm](https://github.com/tswilliamson/nesizm) and [Prizoop](https://github.com/tswilliamson/prizoop) by Tim Williamson (MIT), CG100 ports by xamero; Prizoop changed here to start on OS 02.00 too (`tools/fix-prizoop.py`).
- [Abyss](https://github.com/TheoPetreanu/abyss-cg100) by ~TanksForDying (GPL-2.0-or-later), after Krillion. ABYSS.DAT is CC BY-SA 4.0, with word frequencies from [wordfreq](https://github.com/rspeer/wordfreq) by Robyn Speer and words from [SCOWL](http://wordlist.aspell.net/).

- [Kin](https://github.com/Kin1009): what this fork adds, listed at the top.
- [FL74](https://github.com/FL74): how a model 875 on OS 02.20 can run add-ins, and the tests of it on their own calculator.
- [CG100+](https://github.com/PointOfPressure/cg100-plus): PointOfPressure, Criftal, Kin and bash-zip.

The other CG100 ports, CG100+, Pips and the Bad Apple player are by Casio Unlocked. The originals and their authors are credited above.

## Licence

LGPL-3.0-or-later: see `LICENSE` (the GNU Lesser General Public License v3) and `COPYING` (the GNU General
Public License v3 it builds on). The payload files are not covered by it. CG100+ is GPL-3.0-or-later from 1.0.0;
its source is at [cg100-plus](https://github.com/PointOfPressure/cg100-plus).

Not affiliated with CASIO. Jailbreaking can leave a calculator needing a reflash; use at your own risk.

Questions or a failed flash? Ask in the [Discord](https://discord.gg/RHapgDBtj7). The downloads send their log to us
after each step by themselves, and CG100+'s error log from the calculator (crashes and errors, never your
calculations, answers or files), so there's no need to post them.
