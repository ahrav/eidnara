#!/usr/bin/env bash
# The prototype's cells on the build of its commit (65fbf58a3a), and its controls. Outside seat h545.
# usage: matrix3.sh <scratch dir> <records dir>
set -u
S=$1; rec=$2
here=$(cd "$(dirname "$0")" && pwd)
cell() { # <build> <arm> <n> <part> <room> <limit> <run> [<seed parts>]
  local label="$1-$2-n$3-b$4-r$5${8:+-s$8}-$7"
  SEED_PARTS="${8:-0}" "$here/run.sh" "$label" "$2" "$3" "$4" "$5" "$6" "$S/payload-$1" "$(cat "$S/payload-$1.digest")" "$S/r" "$rec" > /dev/null
}
batch() { for job in "$@"; do cell $job & done; wait; }
batch "proto none 32 1000 0 60 1" "proto none 32 1000 0 60 2" "proto refused 32 1000 16384 240 1" "proto refused 32 1000 32768 240 1" \
      "proto room 32 1000 16384 120 1" "proto room 32 1000 16384 120 2" "proto room 32 1000 32768 120 1" "proto room 32 1000 32768 120 2"
batch "proto room 64 1000 32768 120 1" "proto room 128 1000 32768 120 1" "proto room 32 200 16384 120 1" "proto room 8 4000 16384 120 1" \
      "proto room 32 1000 32768 120 1 64" "proto room 32 1000 32768 120 2 64" "proto room 32 1000 16384 120 1 64" "proto room 32 1000 16384 120 2 64"
batch "proto refused 32 1000 32768 240 1 64" "proto failed 32 1000 32768 240 1" "proto cancelled 32 1000 32768 60 1"
