#!/bin/bash
# Closing the window from its title bar on X11: tools/test-x11-close.sh BIN
# gpui's X11 client held its own state while it ran the app's close handler, whose cx.quit() needs that state:
# "RefCell already borrowed" on every such close (install logs, December 2026). Passes when the app ends by itself with
# exit code 0 and no panic in its log. Needs Xvfb, openbox, wmctrl and lavapipe; exits 77 without them.
set -u
BIN=$(realpath "$1")
for t in Xvfb openbox wmctrl; do command -v $t >/dev/null || { echo "x11 close: skipped, no $t"; exit 77; }; done
ICD=/usr/share/vulkan/icd.d/lvp_icd.json
[ -f $ICD ] || { echo "x11 close: skipped, no lavapipe"; exit 77; }
DIR=$(mktemp -d); PIDS=()
trap 'kill "${PIDS[@]}" 2>/dev/null; wait 2>/dev/null; rm -rf "$DIR"' EXIT
cp "$BIN" "$DIR/app"    # its log is written beside it
Xvfb -displayfd 3 -screen 0 1000x850x24 3>"$DIR/display" >/dev/null 2>&1 & PIDS+=($!)   # picks a free display
for _ in $(seq 100); do [ -s "$DIR/display" ] && break; sleep 0.1; done
[ -s "$DIR/display" ] || { echo "x11 close: FAILED, Xvfb didn't start"; exit 1; }
export DISPLAY=:$(cat "$DIR/display") VK_ICD_FILENAMES=$ICD CU_NO_UPDATE=1
unset WAYLAND_DISPLAY
openbox >"$DIR/wm" 2>&1 & PIDS+=($!)
for _ in $(seq 100); do wmctrl -m >/dev/null 2>&1 && break; sleep 0.1; done
"$DIR/app" >"$DIR/out" 2>&1 & AP=$!; PIDS+=($AP)
# Until the window manager lists it: the close request goes through the window manager.
for _ in $(seq 120); do wmctrl -l 2>/dev/null | grep -q "Casio Unlocked" && break; kill -0 $AP 2>/dev/null || break; sleep 0.5; done
sleep 2
wmctrl -c "Casio Unlocked" || { echo "x11 close: FAILED, no window"; cat "$DIR/out" "$DIR/wm" "$DIR"/casio-unlocked.log; exit 1; }
for _ in $(seq 150); do kill -0 $AP 2>/dev/null || break; sleep 0.1; done
if kill -0 $AP 2>/dev/null; then echo "x11 close: FAILED, still running after 15 s"; exit 1; fi
wait $AP; RC=$?
if [ $RC != 0 ] || grep -q PANIC "$DIR"/casio-unlocked.log || ! grep -q "window closed" "$DIR"/casio-unlocked.log; then
    echo "x11 close: FAILED, exit $RC"; grep -a PANIC "$DIR"/casio-unlocked.log; exit 1
fi
echo "x11 close: ok"
