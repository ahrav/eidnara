#!/bin/sh
# Holds the statements of finished census runs against the registry.
# Usage: census.sh [--write] <census directory> [<census directory> ...]
#
# A census directory is what a run of the isolation target leaves where EIDNARA_STATEMENT_CENSUS_DIR names it:
#   EIDNARA_STATEMENT_CENSUS_DIR=<dir> cargo +1.98 nextest run --profile ci -p daemon --all-features --locked \
#     --test portable_isolation
# and the same with PORTABLE_ISOLATION_DAEMON=build for a real build's daemon. The script takes fresh copies of the
# two stores from a fixture daemon that it starts and ends itself, classes each statement with the Node of line 24
# (node:sqlite), and ends at 0 where every statement that binds no scope stands in registry.tsv, at 1 otherwise.
# With --write it prints a registry of what the runs show.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../../../.." && pwd)
fixture=${EIDNARA_DIRECT_HOST_FIXTURE_BIN:-$repo/target/debug/examples/direct_host_fixture}
mode=""
if [ "${1:-}" = "--write" ]; then mode="--write"; shift; fi
[ $# -ge 1 ] || { echo "usage: census.sh [--write] <census directory> ..." >&2; exit 2; }
tmp=$(realpath "${TMPDIR:-/tmp}")
work=$(mktemp -d "$tmp/census.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -m 700 "$work/r"
XDG_CONFIG_HOME="$work/r/no-user-tier" "$fixture" --state-root "$work/r" > "$work/fixture.out" 2> "$work/fixture.err" &
daemon=$!
tries=0
until grep -q '"status":"ready"' "$work/fixture.out" 2>/dev/null; do
  tries=$((tries + 1))
  [ "$tries" -le 200 ] || { kill "$daemon" 2>/dev/null; echo "the fixture daemon did not start" >&2; exit 2; }
  sleep 0.1
done
kill "$daemon"
wait "$daemon" 2>/dev/null || true
memory="$work/r/eidnara/context/store.db"
kernel="$work/r/eidnara/context/kernel/kernel.sqlite"
node "$here/schema.mjs" "$memory" store.db > "$work/schema-store.jsonl"
node "$here/schema.mjs" "$kernel" kernel.sqlite > "$work/schema-kernel.jsonl"
: > "$work/scope-store.jsonl"
: > "$work/scope-kernel.jsonl"
for census in "$@"; do
  "$here/distinct.sh" "$census" "$tmp" > "$work/distinct.jsonl"
  node "$here/classify.mjs" "$memory" eidnara/context/store.db "$work/distinct.jsonl" > "$work/cls-store.jsonl" 2> /dev/null
  node "$here/classify.mjs" "$kernel" eidnara/context/kernel/kernel.sqlite "$work/distinct.jsonl" > "$work/cls-kernel.jsonl" 2> /dev/null
  node "$here/scope.mjs" "$work/cls-store.jsonl" "$work/schema-store.jsonl" memory >> "$work/scope-store.jsonl"
  node "$here/scope.mjs" "$work/cls-kernel.jsonl" "$work/schema-kernel.jsonl" kernel >> "$work/scope-kernel.jsonl"
done
node "$here/check.mjs" "$here/registry.tsv" "$work/scope-store.jsonl" "$work/scope-kernel.jsonl" $mode
