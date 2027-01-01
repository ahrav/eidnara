#!/usr/bin/env bash
# One case on a fresh data root, beside a daemon of the build that this run starts and stops.
# usage: run.sh <case> <n> <payload dir> <payload manifest digest> <roots dir> <records dir>
# The record is <records dir>/<case>-<n>.log, and the host's meter journal stands beside it.
# SCRUB, where set, is a directory path that the record shows as <scratch>.
set -u
case_name=$1; n=$2; payload=$3; digest=$4; roots=$5; records=$6
here=$(cd "$(dirname "$0")" && pwd)
root="$roots/$case_name-$n"
mkdir -p "$root/home" "$root/cfg" "$records" && mkdir -m 700 "$root/data" || exit 1
bin="$payload/payload/bin/eidnara-host"
bun_dir=$(dirname "$(command -v bun)")
# The daemon, the gateways and the host get this environment and no other: no key and no profile of any model.
in_root() { env -i PATH="/usr/bin:/bin:$bun_dir" HOME="$root/home" XDG_DATA_HOME="$root/data" XDG_CONFIG_HOME="$root/cfg" "$@"; }
meter="$records/$case_name-$n.meter.jsonl"
{
  echo "case $case_name, run $n, on a fresh data root; $(date -u +%Y-%m-%dT%H:%M:%SZ); bun $(bun --version)"
  echo "program sha256: $(sha256sum "$bin" | cut -d ' ' -f 1)"
  echo "start -> $(in_root "$bin" start --payload-dir "$payload" --payload-manifest-digest "$digest" < /dev/null 2>&1)"
  # The daemon runs from the copy of the build under its data root, so the program file names the daemon of this root.
  daemon=$(for p in $(pgrep -f 'eidnara-host serve'); do
    case "$(readlink "/proc/$p/exe" 2>/dev/null)" in "$root/data/eidnara/lifecycle/"*) echo "$p" ;; esac
  done)
  # While the case runs, the daemon's child processes are listed every 50 ms: a model that the daemon ran itself
  # would be a child of it.
  seen="$root/children-seen"; : > "$seen"; : > "$seen.samples"
  if [ -n "$daemon" ]; then
    (while :; do pgrep -P "$daemon" -l >> "$seen"; echo >> "$seen.samples"; sleep 0.05; done) > /dev/null 2>&1 &
    sampler=$!
  fi
  in_root env METER_FILE="$meter" bun "$here/walk.ts" "$case_name" "$bin" gateway
  echo "walk ended with status $?"
  if [ -n "$daemon" ]; then kill "$sampler"; wait "$sampler" 2> /dev/null; fi
  children=$(sort -u "$seen" | tr '\n' ' ')
  echo "daemon: process ${daemon:-not found}; its child processes in $(wc -l < "$seen.samples") looks while the case ran, each 50 ms behind the one before: ${children:-none}"
  echo "daemon: files under model_execution/runs at the end: $(find "$root/data/eidnara/model_execution/runs" -type f | wc -l)"
  echo "daemon's log:"
  sed 's/^/  /' "$root/data/.eidnara-coordination/eidnara.log"
  echo "stop -> $(in_root "$bin" stop 2>&1)"
} 2>&1 | sed "s#${SCRUB:-/nonexistent-scrub}#<scratch>#g" > "$records/$case_name-$n.log"
