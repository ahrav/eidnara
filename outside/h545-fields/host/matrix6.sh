#!/usr/bin/env bash
# The prototype's last form (`c`: the sources of a piece take at most half of what the room leaves beside the system
# text) in every cell that the earlier forms ran, with its controls. Outside seat h545.
# usage: matrix6.sh <scratch dir> <records dir>
set -u
S=$1; rec=$2
here=$(cd "$(dirname "$0")" && pwd)
cell() { # <build> <arm> <n> <part> <room> <limit> <run> [<seed parts> [<kind> <count>]]
  local label="$1-$2-n$3-b$4-r$5${8:+-s$8}${9:+-$9${10}}-$7"
  local repeats=0 corrects=0
  [ "${9:-}" = rep ] && repeats=${10}
  [ "${9:-}" = cor ] && corrects=${10}
  SEED_PARTS="${8:-0}" REPEATS="$repeats" CORRECTS="$corrects" "$here/run.sh" "$label" "$2" "$3" "$4" "$5" "$6" "$S/payload-$1" "$(cat "$S/payload-$1.digest")" "$S/r" "$rec" > /dev/null
}
batch() { for job in "$@"; do cell $job & done; wait; }
batch "c none 32 1000 0 60 1" "c none 32 1000 0 60 2" "c refused 32 1000 16384 240 1" "c refused 32 1000 32768 240 1" \
      "c room 32 1000 16384 120 1" "c room 32 1000 16384 120 2" "c room 32 1000 32768 120 1" "c room 32 1000 32768 120 2" \
      "c room 64 1000 32768 120 1" "c room 128 1000 32768 120 1" "c room 32 200 16384 120 1" "c room 8 4000 16384 120 1"
batch "c room 32 1000 32768 120 1 64" "c room 32 1000 32768 120 2 64" "c room 32 1000 16384 120 1 64" "c room 32 1000 16384 120 2 64" \
      "c refused 32 1000 32768 240 1 64" "c room 32 1000 32768 120 1 64 rep 16" "c room 32 1000 16384 120 1 64 rep 16" \
      "c room 32 1000 32768 120 1 64 cor 16" "c room 32 1000 32768 120 2 64 cor 16" "c room 32 1000 16384 120 1 64 cor 16" "c room 32 1000 65536 120 1 64 cor 16"
