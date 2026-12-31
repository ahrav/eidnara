#!/bin/bash
# m01.sh <record id>: fifteen gateways of the neighbour beta bound; a delete of alpha (its 6 memories written a moment
# before, so the line waits for the daemon's work behind the commit) holds the sixteenth connection; half a second
# behind its start a sixteenth gateway of beta sends its Bind. One record.
S=/data/tsw/tmp/h389.lhcnPC; id=$1
for n in $(seq 1 15); do [ -e $S/gw/n$n/handle ] && [ ! -e $S/gw/n$n/status ] || timeout 30 $S/rig/gw.sh up n$n a beta > /dev/null; done
bound=$(ps -u $(id -un) -o args | grep -c '[e]idnara-host gateway')
$S/rig/seed.sh a alpha - 6 "M$(date +%S%N)" > /dev/null
before=$($S/rig/census.sh a)
t0=$(date +%s%N)
( $S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 > $S/t/m.out 2> $S/t/m.err; echo $? > $S/t/m.rc; echo $(( ($(date +%s%N) - t0) / 1000000 )) > $S/t/m.ms ) &
sleep 0.5; b0=$(date +%s%N); bind=$(timeout 30 $S/rig/gw.sh up n16 a beta | head -1 | cut -c1-200); bms=$(( ($(date +%s%N) - b0) / 1000000 ))
find=$(timeout 20 $S/rig/gw.sh find n1 harbor)
wait
after=$($S/rig/census.sh a)
{
  echo "## $id"
  echo "state: $bound gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before"
  echo "operator \$ host workspace delete-memory --workspace alpha --operator op-1"
  echo "  stdout: $(cat $S/t/m.out)"
  echo "  stderr: $(cut -c1-120 $S/t/m.err) ..."
  echo "  exit: $(cat $S/t/m.rc)   wall: $(cat $S/t/m.ms) ms"
  echo "the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind"
  echo "  answer: $bind   (${bms} ms)"
  echo "  a bound gateway of beta finds meanwhile: $find"
  echo "show before: $before"
  echo "show behind: $after"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/states.log}
timeout 20 $S/rig/gw.sh down n16 > /dev/null 2>&1
