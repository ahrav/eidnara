#!/bin/bash
# Outside seat h718: the error arms, one call kind a sweep, for the three forms.
room="$1"
cd "$(dirname "$0")"
for form in put correct retire; do
  for spec in "eio:fsync 1 3" "eio:pwrite64 1 130" "enospc:pwrite64 1 130" "eio:read 1 2" "eio:lseek 1 2" "eio:pread64 1 70"; do
    set -- $spec
    bun sweep.ts "$room" "$room/$form-$(echo $1 | tr : -).jsonl" $form "$1" "$2" "$3" 16 | tail -1
  done
done
echo ERRORS-DONE
