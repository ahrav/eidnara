#!/bin/sh
# Samples /proc for processes whose program file stands under the checkout's target directory or is the stated fixture,
# and appends each program path once to the file named by $1, until the file $2 appears.
out="$1"; stop="$2"
: > "$out"
while [ ! -e "$stop" ]; do
  for p in /proc/[0-9]*; do
    exe=$(readlink "$p/exe" 2>/dev/null) || continue
    case "$exe" in
      /data/tsw/checkout/target/*|/data/tsw/tmp/h401.*) grep -qxF "$exe" "$out" || echo "$exe" >> "$out";;
    esac
  done
  sleep 0.1
done
