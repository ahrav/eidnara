#!/bin/bash
# Outside seat h718: the cut-start arm over the kinds of call by which a start changes files (pwrite64 1..282 was run before).
room="$1"
cd "$(dirname "$0")"
for spec in "write 1 40" "fsync 1 12" "ftruncate 1 5" "mkdirat 1 4" "fchmod 1 9" "flock 1 26" "rename 1 2" "renameat2 1 2" "unlink 1 2" "unlinkat 1 6" "openat 1 500" "pread64 1 120" "fcntl 1 120"; do
  set -- $spec
  bun startkill.ts "$room" "$room/K-$1.jsonl" "$1" "$2" "$3" 24 | tail -1
done
echo STARTS-DONE
