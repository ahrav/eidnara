#!/bin/bash
# Seat h293: the day with a model that reasons ahead of its tool calls and writes no text beside them. bash matrix-reasons.sh
S=/data/tsw/tmp/h293.fyB2Cg
cd $S/rig || exit 9
n=60
launch() { # harness build(T|A|B) arm day(N|P)
  local harness=$1 build=$2 arm=$3 day=$4
  n=$((n + 1))
  local short=pi; [ "$harness" = opencode ] && short=oc
  local cell=$short-$build-$arm-$day-reasons
  local variant=""; [ "$build" = A ] && variant=2; [ "$build" = B ] && variant=3
  local ttl="" pause=""; [ "$day" = P ] && ttl=10s && pause=6,11,16,21
  H293_VARIANT=$variant H293_TTL=$ttl H293_PAUSE=$pause nohup ./lane.sh f$n $((18400 + n)) $harness $arm $cell 25 keepbodies,reasons > $S/lanes/$cell.log 2>&1 &
  sleep 1.2
}
for harness in pi opencode; do
  launch $harness T offc N
  launch $harness T on N
  launch $harness B offce N
  launch $harness B on N
  launch $harness T offc P
  launch $harness T on P
  launch $harness A offce P
  launch $harness B offce P
done
echo "MATRIX-REASONS-LAUNCHED $n $(date -u +%T)"
