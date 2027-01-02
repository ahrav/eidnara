#!/bin/bash
# Outside seat h718: the product's own stop and restart, and a SIGTERM, while the daemon holds inside one write.
room="$1"
cd "$(dirname "$0")"
for how in stop restart term; do
  for form in put correct retire; do
    for spec in "pwrite64 1 100" "fsync 1 2" "flock 1 3" "fcntl 1 10" "pread64 1 30"; do
      set -- $spec
      H718_STOP=$how bun arms.ts "$room" "$room/S-$how-$form-$1.jsonl" stop $form "$1" "$2" "$3" 12 | tail -1
    done
  done
done
echo STOPS-DONE
