#!/usr/bin/env bash
# The cells that the first pass left: three whose offers were answered `unavailable` by a daemon that still opened its
# store (the driver now sends such an offer again), and the cells on a store that already holds 64 memories.
# usage: matrix2.sh <scratch dir> <records dir>
set -u
S=$1; rec=$2
here=$(cd "$(dirname "$0")" && pwd)
cell() { # <build> <arm> <n> <part> <room> <limit> <run> [<seed parts>]
  local label="$1-$2-n$3-b$4-r$5${8:+-s$8}-$7"
  SEED_PARTS="${8:-0}" "$here/run.sh" "$label" "$2" "$3" "$4" "$5" "$6" "$S/payload-$1" "$(cat "$S/payload-$1.digest")" "$S/r" "$rec" > /dev/null
}
batch() { for job in "$@"; do cell $job & done; wait; }
batch "tip refused 128 1000 32768 400 1" "tip none 128 1000 0 60 1" "a room 64 1000 32768 120 1"
# A store that already holds 64 memories, then 32 parts of about 1,000 bytes.
batch "tip none 32 1000 0 60 1 64" "tip refused 32 1000 32768 240 1 64" "tip refused 32 1000 32768 240 2 64" "tip failed 32 1000 32768 240 1 64" \
      "b room 32 1000 32768 120 1 64" "b room 32 1000 32768 120 2 64" "a room 32 1000 32768 120 1 64"
batch "tip refused 32 1000 16384 120 1 64" "tip failed 32 1000 16384 120 1 64" "tip cancelled 32 1000 16384 60 1 64" \
      "b room 32 1000 16384 120 1 64" "b room 32 1000 16384 120 2 64" "a room 32 1000 16384 120 1 64" "b refused 32 1000 32768 240 1 64"
