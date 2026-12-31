#!/bin/bash
# startprobe.sh: a stopped root is started THREE times; each time the start is timed, and right behind it B's first
# complete Find (first.ts). The root is stopped again behind each look.
# usage: startprobe.sh <root-name> <label> <out-file>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
R="$1"; LABEL="$2"; OUTF="$3"
cd "$S" || exit 1
for i in 1 2 3; do
  s=$(now_ms)
  "$H" "$R" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" > /dev/null 2>&1
  e=$(now_ms)
  bun rig/first.ts "$R" ws-b "$MB" "$LABEL-$i" | jq -c --argjson start_ms "$((e - s))" --arg kernel "$(stat -c %s "$S/$R/eidnara/context/kernel/kernel.sqlite")" '. + {start_ms:$start_ms, kernel_bytes:($kernel|tonumber)}' >> "$OUTF"
  "$H" "$R" stop > /dev/null 2>&1
done
