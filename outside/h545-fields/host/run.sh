#!/usr/bin/env bash
# One run on a fresh data root, beside a daemon of the build that this run starts and stops. Outside seat h545.
# usage: run.sh <label> <arm> <n> <part bytes> <room bytes> <limit seconds> <payload dir> <manifest digest> <roots dir> <records dir>
# The record is <records dir>/<label>.summary.json with <label>.leases.jsonl and <label>.lines.log beside it.
# The data root is deleted at the end; KEEP_ROOT=1 keeps it.
set -u
label=$1; arm=$2; n=$3; part=$4; room=$5; limit=$6; payload=$7; digest=$8; roots=$9; records=${10}
here=$(cd "$(dirname "$0")" && pwd)
root="$roots/$label"
mkdir -p "$root/home" "$root/cfg" "$records" && mkdir -m 700 "$root/data" || exit 1
bin="$payload/payload/bin/eidnara-host"
bun_dir=$(dirname "$(command -v bun)")
# The daemon, the gateways and the host get this environment and no other: no key and no profile of any model.
in_root() { env -i PATH="/usr/bin:/bin:$bun_dir" HOME="$root/home" XDG_DATA_HOME="$root/data" XDG_CONFIG_HOME="$root/cfg" "$@"; }
{
  echo "run $label: arm $arm, n $n, part $part bytes, room $room bytes, limit $limit s; $(date -u +%Y-%m-%dT%H:%M:%SZ); bun $(bun --version)"
  echo "program sha256: $(sha256sum "$bin" | cut -d ' ' -f 1)"
  echo "start -> $(in_root "$bin" start --payload-dir "$payload" --payload-manifest-digest "$digest" < /dev/null 2>&1 | cut -c1-160)"
} > "$records/$label.run.log" 2>&1
in_root env SEED_PARTS="${SEED_PARTS:-0}" REPEATS="${REPEATS:-0}" CORRECTS="${CORRECTS:-0}" bun "$here/drive.ts" "$label" "$arm" "$n" "$part" "$room" "$limit" "$root/data/eidnara/context/store.db" "$records" "$bin" gateway 2>> "$records/$label.run.log"
{
  echo "drive ended with status $?"
  echo "daemon's log, its lines that name capture:"
  grep -i -E "capture|given up|abandon" "$root/data/.eidnara-coordination/eidnara.log" | cut -c1-300 | sed 's/^/  /'
  echo "stop -> $(in_root "$bin" stop 2>&1 | cut -c1-120)"
} >> "$records/$label.run.log" 2>&1
if [ "${KEEP_ROOT:-0}" != 1 ]; then rm -rf "${root:?}"; fi
