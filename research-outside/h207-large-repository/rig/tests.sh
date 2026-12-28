#!/bin/bash
# Seat h207: the tests of the packages the prototype touches, on 24 cores of the host's 96, so that cells measured meanwhile keep the rest.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h207.6BKA4e
cd /data/tsw/checkout
for package in opencode-plugin pi-plugin cli; do
  start=$(date +%s)
  taskset -c 72-95 bun run --cwd packages/$package test > $S/test-$package.log 2>&1
  echo "$package exit=$? seconds=$(( $(date +%s) - start ))" >> $S/tests.log
done
echo TESTS-DONE >> $S/tests.log
