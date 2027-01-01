#!/usr/bin/env bash
# The cells of the table, each on a data root and a daemon of its own. Outside seat h545.
# usage: matrix.sh <scratch dir> <records dir>
# The three payloads stand under <scratch dir>: payload-tip (the default branch at 031e7aab64), payload-b (the prototype,
# the rows give way first) and payload-a (the prototype's first form, the last source gives way first).
set -u
S=$1; rec=$2
here=$(cd "$(dirname "$0")" && pwd)
cell() { # <build> <arm> <n> <part> <room> <limit> <run> [<seed parts>]
  local label="$1-$2-n$3-b$4-r$5${8:+-s$8}-$7"
  SEED_PARTS="${8:-0}" "$here/run.sh" "$label" "$2" "$3" "$4" "$5" "$6" "$S/payload-$1" "$(cat "$S/payload-$1.digest")" "$S/r" "$rec" > /dev/null
}
batch() { for job in "$@"; do cell $job & done; wait; }
# The main cells: 32 parts of about 1,000 bytes; rooms of 16,384 and 32,768 bytes.
batch "tip none 32 1000 0 60 1" "tip none 32 1000 0 60 2" \
      "tip refused 32 1000 16384 240 1" "tip refused 32 1000 16384 240 2" "tip refused 32 1000 32768 240 1" "tip refused 32 1000 32768 240 2" \
      "tip failed 32 1000 16384 240 1" "tip failed 32 1000 16384 240 2" "tip failed 32 1000 32768 240 1" "tip failed 32 1000 32768 240 2" \
      "tip cancelled 32 1000 16384 120 1" "tip cancelled 32 1000 32768 120 1"
batch "b none 32 1000 0 60 1" "b none 32 1000 0 60 2" "b refused 32 1000 16384 240 1" "b refused 32 1000 32768 240 1" \
      "b room 32 1000 16384 120 1" "b room 32 1000 16384 120 2" "b room 32 1000 32768 120 1" "b room 32 1000 32768 120 2" \
      "a room 32 1000 16384 120 1" "a room 32 1000 16384 120 2" "a room 32 1000 32768 120 1" "a room 32 1000 32768 120 2"
# More parts than one piece holds, at a room of 32,768 bytes.
batch "tip refused 64 1000 32768 300 1" "tip refused 128 1000 32768 400 1" "b room 64 1000 32768 120 1" "b room 128 1000 32768 120 1" \
      "tip none 64 1000 0 60 1" "tip none 128 1000 0 60 1" "a room 64 1000 32768 120 1" "a room 128 1000 32768 120 1"
# Other sizes of a part, at a room of 16,384 bytes.
batch "tip refused 32 200 16384 240 1" "b room 32 200 16384 120 1" "a room 32 200 16384 120 1" "tip none 32 200 0 60 1" \
      "tip refused 8 4000 16384 240 1" "b room 8 4000 16384 120 1" "a room 8 4000 16384 120 1" "tip none 8 4000 0 60 1" \
      "tip failed 8 4000 16384 240 1"
