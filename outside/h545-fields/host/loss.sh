#!/usr/bin/env bash
# A part that alone is larger than the host's room, followed to its end on one data root. Outside seat h545.
# usage: loss.sh <label> <arm refused|room> <room bytes> <second room or 0> <payload dir> <manifest digest> <roots dir> <records dir>
# Behind each round that ends with every waiting part paused, the daemon is stopped and started again: the contract
# says that a start of the daemon ends such a rest. The record is <records dir>/<label>.loss.log.
set -u
label=$1; arm=$2; room=$3; room2=$4; payload=$5; digest=$6; roots=$7; records=$8
here=$(cd "$(dirname "$0")" && pwd)
root="$roots/$label"
mkdir -p "$root/home" "$root/cfg" "$records" && mkdir -m 700 "$root/data" || exit 1
bin="$payload/payload/bin/eidnara-host"
bun_dir=$(dirname "$(command -v bun)")
in_root() { env -i PATH="/usr/bin:/bin:$bun_dir" HOME="$root/home" XDG_DATA_HOME="$root/data" XDG_CONFIG_HOME="$root/cfg" "$@"; }
log="$records/$label.loss.log"
start() { echo "start -> $(in_root "$bin" start --payload-dir "$payload" --payload-manifest-digest "$digest" < /dev/null 2>&1 | cut -c1-110)" >> "$log"; }
stop() { echo "stop -> $(in_root "$bin" stop 2>&1 | cut -c1-110)" >> "$log"; }
echo "loss $label: arm $arm, room $room, second room $room2; $(date -u +%Y-%m-%dT%H:%M:%SZ); program sha256 $(sha256sum "$bin" | cut -d ' ' -f 1)" > "$log"
start
offer=1
for round in 1 2 3 4 5 6; do
  echo "== round $round, $(date -u +%H:%M:%SZ)" >> "$log"
  in_root bun "$here/loss.ts" "$label" "$arm" "$room" "$room2" 420 "$offer" "$root/data/eidnara/context/store.db" "$records" "$bin" gateway > /dev/null 2>> "$log"
  status=$?
  offer=0
  if [ "$status" -ne 10 ]; then break; fi
  echo "-- every part that waits is paused: the daemon is stopped and started again, $(date -u +%H:%M:%SZ)" >> "$log"
  stop; start
done
echo "== the end, $(date -u +%H:%M:%SZ); the last round ended with status $status" >> "$log"
in_root bun "$here/find.ts" "$label" "$records" "$bin" gateway > /dev/null 2>> "$log"
echo "the daemon's log, its lines that name a source given up or a capture failure:" >> "$log"
grep -i -E "given up|abandon|capture.*fail|fail.*capture" "$root/data/.eidnara-coordination/eidnara.log" | cut -c1-260 | sed 's/^/  /' >> "$log"
stop
if [ "${KEEP_ROOT:-0}" != 1 ]; then rm -rf "${root:?}"; fi
