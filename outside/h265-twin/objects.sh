#!/bin/bash
# objects.sh <snapshot dir>: the evidence objects of a stopped root against the evidence rows that name them.
#   orphans: objects on disk that no live evidence names; dangling: live evidence whose object is not on disk.
snap="$1"; tmp="$(mktemp -d "${TMPDIR:-/tmp}/objects.XXXXXX")"
cp "$snap/root/eidnara/context/kernel/kernel.sqlite" "$tmp/k.db"
for side in -wal -shm; do [ -f "$snap/root/eidnara/context/kernel/kernel.sqlite$side" ] && cp "$snap/root/eidnara/context/kernel/kernel.sqlite$side" "$tmp/k.db$side"; done
( cd "$snap/root/eidnara/context/kernel/artifacts/objects" 2>/dev/null && find . -type f | sed 's|^\./||; s|/||' | sort ) > "$tmp/disk.txt"
sqlite3 "$tmp/k.db" "select distinct artifact_digest from evidence_meta where invalidated_commit_seq is null order by 1" > "$tmp/live.txt"
echo "$(basename "$snap"): on disk $(wc -l < "$tmp/disk.txt"), named by live evidence $(wc -l < "$tmp/live.txt"), orphans $(comm -23 "$tmp/disk.txt" "$tmp/live.txt" | wc -l), dangling $(comm -13 "$tmp/disk.txt" "$tmp/live.txt" | wc -l)"
rm -rf "$tmp"
