#!/bin/bash
# Seat h299: starts the named runs side by side, each with a peer and a port of its own: launch.sh <story>:<harness> ...
S=/data/tsw/tmp/h299.VbNU
cd $S/rig || exit 9
port=${PORT0:-18310}
for spec in "$@"; do
  story=${spec%%:*}; harness=${spec##*:}
  name=$story-$harness; [ "$harness" = opencode ] && name=$story-oc; name=$name$H299_TAG
  (timeout 1500 /usr/bin/bun story.ts "$story" "$harness" "$port" > "$S/out/$name.log" 2>&1; echo "exit $?" >> "$S/out/$name.log") &
  port=$((port + 1))
done
wait
echo "LAUNCH-DONE $(date -u +%T)"
