#!/bin/bash
# Outside seat h718: the tool-mode arm and the ended-gateway arm, for the three forms.
room="$1"
cd "$(dirname "$0")"
for form in put correct retire; do
  for spec in "pwrite64 1 130" "fsync 1 2" "flock 1 3" "lseek 1 2" "read 1 2" "fcntl 1 14" "pread64 1 50"; do
    set -- $spec
    bun arms.ts "$room" "$room/T-$form-$1.jsonl" tools $form "$1" "$2" "$3" 16 | tail -1
  done
done
for form in put correct retire; do
  for spec in "pwrite64 1 120" "fsync 1 2" "flock 1 3" "lseek 1 2" "read 1 2" "fcntl 1 14" "pread64 1 40"; do
    set -- $spec
    bun arms.ts "$room" "$room/G-$form-$1.jsonl" gateway $form "$1" "$2" "$3" 16 | tail -1
  done
done
echo ARMS-DONE
