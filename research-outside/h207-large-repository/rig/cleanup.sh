#!/bin/bash
# Seat h207: frees what a finished cell no longer needs (its copy of the repository, the daemon's payload and closures,
# OpenCode's own data, the raw strace files); keeps out/, logs/, the daemon's log and the context stores.
S=/data/tsw/tmp/h207.6BKA4e
for cell in $S/c/*/; do
  name=$(basename $cell)
  case $name in w4-*) continue;; esac
  grep -q 'driver done' $cell/out/driver.log 2>/dev/null || continue
  rm -rf $cell/p $cell/outside $cell/d/eidnara/lifecycle $cell/d/eidnara/harness-closures $cell/d/eidnara/host-bootstrap $cell/d/opencode $cell/out/strace $cell/pi/cache $cell/oc/cache $cell/wrap-*
done
du -sh $S/c | cut -f1
