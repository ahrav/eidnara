#!/usr/bin/env bash
# store-open.sh <room>: the Kernel store's file closed to its owner at the daemon's start and opened again 8 seconds
# later, on both builds; the reference client asks every 10 seconds whether the memory is found, with no restart.
room=${1:?room}
for who in 1 2; do
  c="$room/c$who"
  if [ "$who" = 1 ]; then bin="$c/build/payload/bin/eidnara-host"; label="release 1"; else bin=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; label="the tip"; fi
  under() { env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$@"; }
  ask() {
    out=$(under "$room/c1/build/reference_client" ws-r ferry "$bin" gateway 2>&1); code=$?
    if echo "$out" | grep -q '"results":\[{'; then echo "finds the memory (exit $code)"
    else echo "$(echo "$out" | grep -v '"event"' | tail -2 | tr '\n' ' ') (exit $code)"; fi
  }
  store="$c/data/eidnara/context/kernel/kernel.sqlite"
  under "$bin" stop < /dev/null > /dev/null
  chmod 000 "$store"
  under "$bin" start < /dev/null > /dev/null
  began=$(date +%s)
  echo "$label, the store's file at mode $(stat -c %a "$store"), $(( $(date +%s) - began )) s behind the start: $(ask)"
  sleep 8; chmod 600 "$store"
  echo "$label, mode put back to $(stat -c %a "$store") at $(( $(date +%s) - began )) s"
  for _ in 1 2 3 4 5 6 7 8; do sleep 10; echo "$label, $(( $(date +%s) - began )) s behind the start: $(ask)"; done
done
