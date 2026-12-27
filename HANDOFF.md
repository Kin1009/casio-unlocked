# Handoff: the 875 on OS 02.20, on top of Casio Unlocked 2.0.2

27 Dec 2026. Branch `claude/project-thread-fsz7wb`, which goes on from `os220-875-v2` (4cbffd7). Ready but for the steps
below.
Read AGENTS.md first: its rules hold here, above all the ones that keep calculators alive.

## State

- Upstream is still at 2.0.2 (5d175ac): nothing to merge, 27 Dec 2026, 13:25 UTC.
- An 875 on 02.20 gets the 15 MB storage in every build. `--features storage-875` only adds the one for 02.00.
- An 875 with no OS gets 02.20. With files left in the 4.7 MB storage it gets the 4.7 MB OS, which keeps them.
- eActivity is in Games and apps: `CGEACT.CGP`, then `EACT.g3a`. CG100+ never removes `CGEACT.CGP`.
- Erase and restore: the payload's 02.20 for an 875 has an 876's start-up code, so the calculator's is compared with the one
  in CASIO's 02.00 for the 875. Its hash is pinned as read off a real 875; the self-test compares the two.

## Checked, on Linux

- Release build (stub payload) and clippy with and without `storage-875`: no new warnings. Windows: compiles.
- Self-test with a made-up payload (made-up apps, menu, flasher and 02.00; pins of the real files replaced): passed, 550
  checks, 636 with `storage-875`. This says nothing about the real files.

## Not checked

- Self-test with the real payload. Windows self-test (Wine crashes in the container used). macOS build of this commit.
- Nothing of this branch has been run on a calculator. 15 MB on 02.20 was flashed on a real 875 with an earlier build.

## On the Mac, in this order

1. `git fetch fork && git merge --ff-only fork/claude/project-thread-fsz7wb`
2. Build eActivity (`./build.sh eactivity` in cg100-plus), then `python3 -I tools/handoff-875-payload.py .../cg100-plus/eactivity`.
   It mends payload/ (checks 1 and 2 of the old list), adds eActivity and puts the hash of the flashed image into
   `src/selftest.rs`. It stops without changing anything if the image isn't the flashed one. Commit src/selftest.rs.
3. For the newest CG100+ inside the app: its default build has no giac, which is meant, so
   `CG_NO_GIAC=1 tools/pack-payload.sh cgplus BUILD DATE NEWS...` (without it `cgplus-list.py` refuses a build that lacks giac). The app takes the list on the net when its version is the same or
   later: to install this CG100+ and not upstream's, its version has to be higher. That script uses GNU sed.
4. `cargo build --release && target/release/casio-unlocked selftest`, and once more with `--features storage-875`.
   Both have to say SELFTEST PASSED. Never loosen a check for it.
5. The four pull requests below are merged into `main` of Kin1009/casio-unlocked (Kin's approval, 27 Dec 2026). Take `main`,
   put the hash from step 2 (`TESTED_875_220` in `src/selftest.rs`) into it, do step 2's script and step 3 there for the payload,
   and run the self-test (plain build). It has to pass before anyone uses a build of `main` on a calculator, and before the
   pull request to upstream, which also waits for Kin's go. Commit and push the hash.

## Pull requests

This branch stays as it is, for the Mac. `main` has the same work without the 15 MB image for 02.00 (`storage-875`), which
isn't proven on a calculator, and without this file and its script: `875-storage`, `eactivity`, `macos` and `erase-restore`,
all merged. Until the hash is in, the self-test on `main` fails on that one check, and only compiles for Linux and Windows
have been made: not yet for macOS.

## Not in this repo, on purpose

`payload/` with CASIO's OS images, the flasher, the menu and the apps; calculator dumps; the emulator's test data; the
built CG100+ and eActivity files. Never commit or upload them.
