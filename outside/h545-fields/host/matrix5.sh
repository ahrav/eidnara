#!/usr/bin/env bash
# Corrections: a store that holds 64 memories, then 32 parts of which the first 16 each change a stored rule. The
# host's model names the stored rule's row as the one that the message replaces where the piece holds that row, and
# can name none where it does not. Outside seat h545.
# usage: matrix5.sh <scratch dir> <records dir>
set -u
S=$1; rec=$2
here=$(cd "$(dirname "$0")" && pwd)
cell() { # <build> <arm> <n> <part> <room> <limit> <run> <seed parts> <corrections>
  local label="$1-$2-n$3-b$4-r$5-s$8-cor$9-$7"
  SEED_PARTS="$8" CORRECTS="$9" "$here/run.sh" "$label" "$2" "$3" "$4" "$5" "$6" "$S/payload-$1" "$(cat "$S/payload-$1.digest")" "$S/r" "$rec" > /dev/null
}
batch() { for job in "$@"; do cell $job & done; wait; }
batch "tip none 32 1000 0 60 1 64 16" "tip refused 32 1000 32768 240 1 64 16" "tip refused 32 1000 16384 240 1 64 16" \
      "proto room 32 1000 32768 120 1 64 16" "proto room 32 1000 16384 120 1 64 16" \
      "a room 32 1000 32768 120 1 64 16" "a room 32 1000 16384 120 1 64 16" "tip none 32 1000 0 60 2 64 16" "proto room 32 1000 32768 120 2 64 16" \
      "tip failed 32 1000 16384 240 1 64 16" "proto room 32 1000 65536 120 1 64 16"
