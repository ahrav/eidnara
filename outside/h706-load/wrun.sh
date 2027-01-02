#!/bin/bash
# usage: wrun.sh <name> <chaos> <minutes> <workers> <lanes> <timeout ms> [think ms] ; seat h706: one daemon on a root of its own, harness-like clients, then the daemon stopped and the root removed.
S=/data/tsw/tmp/h706.1jT5yo
name="$1"; chaos="$2"; minutes="$3"; workers="$4"; lanes="$5"; timeout="$6"; think="${7:-0}"
root="$S/r-$name"; out="$S/out/$name"; project="$S/proj/$name"
mkdir -p "$out" "$project" || exit 1
"$S/s/daemon.sh" "$root" start > "$out/daemon-start.json" 2>&1 || { echo "start failed"; exit 1; }
dp=""
for p in $(ps -eo pid,args | awk '$2=="eidnara-host" && $3=="serve"{print $1}'); do
  if readlink /proc/$p/fd/* 2>/dev/null | grep -q "^$root/"; then dp=$p; fi
done
test -n "$dp" || { echo "no daemon pid for $root"; exit 1; }
echo "$dp" > "$out/daemon.pid"
date -u +%FT%TZ > "$out/started"
PATH=/opt/node/line-24/bin:$PATH bun run "$S/s/wsoak.ts" "$root" "$project" "$out" "$dp" "$workers" "$lanes" "$minutes" "$chaos" "$timeout" "$think" > "$out/soak.log" 2>&1
echo "soak exit=$?" >> "$out/soak.log"
date -u +%FT%TZ > "$out/ended"
if readlink /proc/$dp/fd/* 2>/dev/null | grep -q "^$root/"; then kill -CONT "$dp" 2>/dev/null; fi
"$S/s/daemon.sh" "$root" status > "$out/daemon-status-end.json" 2>&1
"$S/s/daemon.sh" "$root" stop > "$out/daemon-stop.json" 2>&1
tail -c 200000 "$root/.eidnara-coordination/eidnara.log" > "$out/daemon-log-tail.txt" 2>/dev/null
if [ -z "$H706_KEEP_ROOT" ]; then case "$root" in "$S"/r-*) rm -rf "${root:?}" ;; esac; fi
echo done > "$out/done"
