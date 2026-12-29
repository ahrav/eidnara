#!/bin/bash
# Seat h293: the final matrix, one lane a cell. bash matrix.sh
S=/data/tsw/tmp/h293.fyB2Cg
cd $S/rig || exit 9
n=0
launch() { # harness build(T|A|B) arm day(N|P) [pt]
  local harness=$1 build=$2 arm=$3 day=$4 pt=$5
  n=$((n + 1))
  local short=pi; [ "$harness" = opencode ] && short=oc
  local cell=$short-$build-$arm-$day; [ -n "$pt" ] && cell=$cell-pt$pt
  local variant=""; [ "$build" = A ] && variant=2; [ "$build" = B ] && variant=3
  local ttl="" pause=""; [ "$day" = P ] && ttl=10s && pause=6,11,16,21
  H293_VARIANT=$variant H293_TTL=$ttl H293_PAUSE=$pause H293_PT=$pt nohup ./lane.sh f$n $((18400 + n)) $harness $arm $cell 25 keepbodies > $S/lanes/$cell.log 2>&1 &
  echo $! > $S/lanes/$cell.pid
  sleep 1.2
}
for harness in pi opencode; do
  for day in N P; do
    launch $harness T offc $day
    launch $harness T on $day
    launch $harness A offce $day
    launch $harness B offce $day
    launch $harness B on $day
  done
  launch $harness B offce N 5
  launch $harness B offde N
  launch $harness B offne N
  launch $harness A offde N
  launch $harness A offne N
  launch $harness T offd N
  launch $harness T offn N
done
echo "MATRIX-LAUNCHED $n $(date -u +%T)"
