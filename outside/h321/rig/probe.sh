#!/bin/bash
# Seat h321: the product's commands alone behind a link in one place, person x (a copy of p's state behind the day). bash probe.sh <place> [relative path below the data home]
S=/data/tsw/tmp/h321.B1pic7
place=$1
X=${PROBE_PERSON:-x}; SRC=${PROBE_SRC:-p}
source /home/tsw/research/outside/rig/env.sh $X || exit 9
H=$S/$X; D=$S/d2/$X
HOSTBIN=$H/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
[ -x "$HOSTBIN" ] && (cd "$H" && timeout 60 eidnara daemon stop > /dev/null 2>&1)
pkill -u "$(id -u)" -f "$H/.local/share/eidnara/lifecycle/generations" 2>/dev/null; pkill -u "$(id -u)" -f "$D/" 2>/dev/null; sleep 0.5
for d in .config .local .pi work; do rm -rf "$H/$d"; done; rm -rf "$S/t/$X" "$D"
mkdir -p "$H" "$S/t/$X"; mkdir -p -m 700 "$D"
for d in .config .local .pi work; do cp -a "$S/snap/$SRC/home/$d" "$H/"; done
[ -d "$H/eidnara-install" ] || cp -a "$S/snap/$SRC/home/eidnara-install" "$H/"
cd "$H" || exit 8
mv_link() { mv "$1" "$2" && ln -s "$2" "$1" && echo "moved $1 to $2 and left the link"; }
case "$place" in
  none) echo "no link" ;;
  datahome) mv_link "$H/.local/share" "$D/share" ;;
  datahome775) chmod 775 "$H/.local"; mv_link "$H/.local/share" "$D/share" ;;
  datahome-t777) mkdir -m 700 "$D/big"; mv "$H/.local/share" "$D/big/share"; chmod 777 "$D/big"; ln -s "$D/big/share" "$H/.local/share"; ls -ld "$D/big" "$H/.local/share" | cut -c1-140 ;;
  datahome-t775) mkdir -m 700 "$D/big"; mv "$H/.local/share" "$D/big/share"; chmod 775 "$D/big"; ln -s "$D/big/share" "$H/.local/share"; ls -ld "$D/big" "$H/.local/share" | cut -c1-140 ;;
  datahome-t1777) mkdir -m 700 "$D/big"; mv "$H/.local/share" "$D/big/share"; chmod 1777 "$D/big"; ln -s "$D/big/share" "$H/.local/share"; ls -ld "$D/big" "$H/.local/share" | cut -c1-140 ;;
  datahome-gone) mv_link "$H/.local/share" "$D/share"; mv "$D/share" "$D/share.not-mounted"; ls -ld "$H/.local/share" | cut -c40-200; ls "$D" ;;
  datahome-long) L="$D/a-volume-with-a-long-name-0123456789/users-0123456789-0123456789/share"; mkdir -p -m 700 "$(dirname "$L")"; chmod 700 "$D/a-volume-with-a-long-name-0123456789"; mv "$H/.local/share" "$L"; ln -s "$L" "$H/.local/share"; echo "the link: $H/.local/share (${#H} + 13 bytes) -> $L ($(printf %s "$L" | wc -c) bytes)" ;;
  datahome-gone-ro) mkdir -m 700 "$D/mnt"; mv "$H/.local/share" "$D/mnt/share"; ln -s "$D/mnt/share" "$H/.local/share"; mv "$D/mnt" "$D/mnt.not-mounted"; mkdir -m 555 "$D/mnt"; ls -ld "$D/mnt" | cut -c1-60 ;;
  below:*) rel=${place#below:}; mkdir -p "$H/.local/share/$rel"; mv_link "$H/.local/share/$rel" "$D/$(basename "$rel")" ;;
  *) echo "no such place"; exit 6 ;;
esac
run() { echo "\$ $*"; "$@" 2>&1 | head -n "${LINES_MAX:-9}" | cut -c1-900; echo "[exit ${PIPESTATUS[0]}]"; }
run eidnara daemon status
run eidnara daemon start
run "$HOSTBIN" status
run eidnara daemon status
run eidnara daemon stop
echo "PROBE-DONE $place $(date -u +%T)"
