#!/bin/bash
# run-many.sh OUT.jsonl ROOT...: the checker over many roots, one JSON line a root (seat h260).
# Runs up to 16 checks at once. Each check writes a file of its own, since a line longer than a pipe's buffer
# from two writers at once can interleave; the files are joined at the end.
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=${H260_SCRATCH:-/data/tsw/tmp/h260.FVfAD5}/chk
mkdir -p "$TMPDIR"
out=$1; shift
here=$(cd "$(dirname "$0")" && pwd)
parts=$(mktemp -d "$TMPDIR/parts.XXXXXX")
printf '%s\n' "$@" | nl -w1 -s' ' | xargs -P 16 -L 1 sh -c 'bun "$0/rootcheck.ts" "$3" --json > "$1/$2.json" 2>"$1/$2.err"' "$here" "$parts"
cat "$parts"/*.json > "$out"
cat "$parts"/*.err | head -5
rm -rf "$parts"
wc -l < "$out"
