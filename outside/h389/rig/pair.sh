#!/bin/bash
# pair.sh <record id> <state> <line of operator 1> <line of operator 2> [delay of the second, seconds]: two operators'
# lines at once under one data root, each recorded with its streams, status and time; `show` before and behind.
S=/data/tsw/tmp/h389.lhcnPC
id=$1; state=$2; l1=$3; l2=$4; delay=${5:-0}; root=${ROOT:-a}
pre="host() { XDG_DATA_HOME=$S/$root XDG_CONFIG_HOME=$S/cfg-$root ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }"
run() { # n line
  local t0=$(date +%s%N)
  timeout ${TMO:-120} env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p X=$S/x bash -c "$pre; cd $S/p; $2" > $S/t/p$1.out 2> $S/t/p$1.err; echo $? > $S/t/p$1.rc
  echo $(( ($(date +%s%N) - t0) / 1000000 )) > $S/t/p$1.ms
}
before=$(WS="${WS:-alpha beta}" $S/rig/census.sh $root)
run 1 "$l1" & ( sleep $delay; run 2 "$l2" ) & wait
after=$(WS="${WS:-alpha beta}" $S/rig/census.sh $root)
{
  echo "## $id"
  echo "state: $state"
  for n in 1 2; do
    l=$l1; [ $n = 2 ] && l=$l2
    echo "operator $n \$ $l"
    echo "  stdout: $(cat $S/t/p$n.out)"
    echo "  stderr: $(cut -c1-330 $S/t/p$n.err)"
    echo "  exit: $(cat $S/t/p$n.rc)   wall: $(cat $S/t/p$n.ms) ms"
  done
  echo "show before: $before"
  echo "show behind: $after"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/states.log}
