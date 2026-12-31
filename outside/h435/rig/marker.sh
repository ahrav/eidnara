#!/bin/bash
# marker.sh: how often a marker word stands in the bytes under one data root, the payload's copy left out.
# usage: marker.sh <root-name> <marker>
# Prints one JSON line: occurrences in all files, the count of files that hold it, and the occurrences in the Kernel
# store's file, its log, the Memory Store's file and its log.
S=/data/tsw/tmp/h435-fFtx8a
root="$1"; marker="$2"
cd "$S/$root" 2>/dev/null || { printf '{"root":"%s","marker":"%s","root_exists":false,"occurrences":0,"files":0}\n' "$root" "$marker"; exit 0; }
occ() { [ -f "$1" ] && { grep -a -o -F -e "$marker" "$1" | wc -l; } || echo 0; }
all=$(grep -r -a -o -F -e "$marker" --exclude-dir=generations . 2>/dev/null | wc -l)
files=$(grep -r -a -l -F -e "$marker" --exclude-dir=generations . 2>/dev/null | wc -l)
K=eidnara/context
printf '{"root":"%s","marker":"%s","root_exists":true,"occurrences":%s,"files":%s,"kernel":%s,"kernel_wal":%s,"store":%s,"store_wal":%s}\n' \
  "$root" "$marker" "$all" "$files" "$(occ $K/kernel/kernel.sqlite)" "$(occ $K/kernel/kernel.sqlite-wal)" "$(occ $K/store.db)" "$(occ $K/store.db-wal)"
