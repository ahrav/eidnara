#!/bin/sh
# The whole target portable_build of outside seat h716's branch, run again one time after the other, with nothing else at work.
set -u
cd /data/tsw/checkout || exit 1
PATH=/opt/node/line-24/bin:$PATH
export PATH
OUT=/home/tsw/research/outside/records
: > "$OUT/rerun-target.log"
for i in 1 2 3; do
  CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build > "$OUT/rerun-target-$i.log" 2>&1
  echo "run $i exit $? ($(git rev-parse --short=10 HEAD)) $(grep 'test result' "$OUT/rerun-target-$i.log")" >> "$OUT/rerun-target.log"
done
echo done >> "$OUT/rerun-target.log"
