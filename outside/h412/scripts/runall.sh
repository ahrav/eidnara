#!/bin/bash
# Runs the four tellings, each run with its records in a directory of its own.
S=/data/tsw/tmp/h412.3Lvk
cd /data/tsw/checkout/packages/e2e-tests || exit 9
for run in "$@"; do
  mkdir -p "$S/out/$run"
  git -C /data/tsw/checkout rev-parse HEAD > "$S/out/$run/commit"
  date -u +%Y-%m-%dT%H:%M:%SZ > "$S/out/$run/began"
  PATH=/opt/node/line-24/bin:$PATH TMPDIR=$S/w H412_OUT=$S/out/$run H412_PINNED=$S/pinned/build/payload/bin/eidnara-host H412_OLDER=$S/eidnara-host-2026.12.29 \
    timeout 1500 bun scripts/h412-second-start.ts > "$S/out/$run/stdout.log" 2> "$S/out/$run/stderr.log"
  echo $? > "$S/out/$run/status"
  date -u +%Y-%m-%dT%H:%M:%SZ > "$S/out/$run/ended"
done
