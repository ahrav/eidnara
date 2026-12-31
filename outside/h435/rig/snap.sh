#!/bin/bash
# snap.sh: the bytes of one data root at one moment.
# usage: snap.sh <root-name> <label> <out-dir>
# Writes <out-dir>/<label>.sha: "<sha256>  <path below the root>" for every regular file of the root other than the
# payload's copy (eidnara/lifecycle/generations), sorted by path, and prints one JSON line with the file count, the
# bytes of the root without that copy, and the bytes of the Kernel store and the Memory Store with their logs.
S=/data/tsw/tmp/h435-fFtx8a
root="$1"; label="$2"; out="$3"
mkdir -p "$out"; out=$(cd "$out" && pwd)
cd "$S/$root" || exit 1
find . -type f -not -path './eidnara/lifecycle/generations/*' -print0 2>/dev/null | sort -z | xargs -0 -r sha256sum 2>/dev/null > "$out/$label.sha"
files=$(wc -l < "$out/$label.sha")
bytes=$(find . -type f -not -path './eidnara/lifecycle/generations/*' -printf '%s\n' 2>/dev/null | awk '{s+=$1} END {print s+0}')
sz() { stat -c %s "$1" 2>/dev/null || echo 0; }
K=eidnara/context
printf '{"root":"%s","label":"%s","files":%s,"bytes":%s,"kernel":%s,"kernel_wal":%s,"store":%s,"store_wal":%s}\n' \
  "$root" "$label" "$files" "$bytes" "$(sz $K/kernel/kernel.sqlite)" "$(sz $K/kernel/kernel.sqlite-wal)" "$(sz $K/store.db)" "$(sz $K/store.db-wal)"
