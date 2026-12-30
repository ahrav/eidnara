#!/bin/bash
# Seat h307, wave 4: OpenCode's day under the portal and under "no route" with the third prototype on (an error that
# says that no answer of the provider's form arrived is the provider's), and a clean day with it. The same days on the
# default branch are wave 1's oc-portal, oc-noroute and oc-c1.
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
DAY=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
port=47000
next() { port=$((port + 10)); }
EIDNARA_H307_NO_ANSWER_IS_PROVIDER=1 outside-h307/launch.sh opencode oc-c-n $port "${DAY[@]}" --fixture "$S/fixture-tip"; next
for k in portal noroute; do
  EIDNARA_H307_NO_ANSWER_IS_PROVIDER=1 outside-h307/launch.sh opencode oc-$k-n $port "${DAY[@]}" --state $k --fixture "$S/fixture-tip"; next
  # The default branch's arm once more, beside wave 1's.
  outside-h307/launch.sh opencode oc-$k-2 $port "${DAY[@]}" --state $k --fixture "$S/fixture-tip"; next
done
date -u
