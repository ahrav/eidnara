#!/usr/bin/env bash
# seat h515: bindbench.sh <rounds>: the time of a bound mapped Bind (version 2) on the tip's release build and on the prototype's, turn by turn,
# on the data root kbig, at gamma (1,000 memories) and at eps (10); three sets of 30 a build and a round.
export ROOT=kbig
S=/data/tsw/tmp/h515.PBlvGe
for round in $(seq 1 "$1"); do
  for b in rel relp; do
    export BUILD=$b; . "$S/env.sh"
    echo "-- round $round, $b ($( [ $b = rel ] && echo "the tip's release build" || echo "the prototype's release build"))"; upr > /dev/null; sleep 2
    for set in 1 2 3; do printf '  %-5s gamma '; "$S/bindtime.sh" 30 "$(cat $S/bind-gamma.json)"; done | sed "s/^  /  $b/"
    for set in 1 2 3; do printf '  %-5s eps   '; "$S/bindtime.sh" 30 "$(cat $S/bind-eps.json)"; done | sed "s/^  /  $b/"
    host stop > /dev/null 2>&1
  done
done
