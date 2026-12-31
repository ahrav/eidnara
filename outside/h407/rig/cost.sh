#!/bin/bash
# cost.sh: what the prototype's read costs a `workspace show`, end to end (seat h407): the wall time of the command, a
# process a look, on data root d, for a workspace whose 600 memories a delete took (three batches) and for one of 5
# live memories that no order changed; 40 looks each, first twice with the default branch's program and daemon (the
# same build against itself), then with the prototype's program and daemon over the same root.
S=/data/tsw/tmp/h407.idhBxC
export ROOT=d OUT=$S/out4
mkdir -p $OUT $S/cfg-d; [ -d $S/d ] || mkdir -m 700 $S/d
cd /data/tsw/checkout
looks() { # label, workspace
  local i t0 ms all=""
  for i in $(seq 1 40); do
    t0=$(date +%s%N); $S/rig/host.sh d workspace show --workspace $2 > $S/t/cost.out 2> /dev/null; ms=$(( ($(date +%s%N) - t0) / 10000 ))
    all="$all $ms"
  done
  # hundredths of a millisecond, sorted: the least, the median (the mean of the 20th and 21st), the greatest
  echo "$1 | $2 | $(echo $all | tr ' ' '\n' | sort -n | awk '{v[NR]=$1} END {printf "min %.2f ms, median %.2f ms, max %.2f ms, n %d", v[1]/100, (v[20]+v[21])/200, v[NR]/100, NR}') | $(head -c 150 $S/t/cost.out)" | tee -a $OUT/cost.log
}
if [ "$1" = "setup" ]; then
  $S/rig/host.sh d start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $(cat $S/digest.txt) < /dev/null > $OUT/start.txt 2>&1
  sleep 2
  $S/rig/seed.sh d w-big - 600 big > $OUT/seed.log 2>&1
  $S/rig/seed.sh d w-small - 5 small >> $OUT/seed.log 2>&1
  grep -c 'rc=0' $OUT/seed.log
  LOG=$OUT/cost-acts.log $S/rig/t.sh C01 first "host workspace show --workspace w-big"
  LOG=$OUT/cost-acts.log TMO=300 $S/rig/t.sh C02 first "host workspace delete-memory --workspace w-big --operator opr-big"
  LOG=$OUT/cost-acts.log $S/rig/t.sh C03 first "host workspace show --workspace w-big"
  sleep 40
fi
if [ "$1" = "main" ]; then
  for pass in 1 2; do looks "default branch's build, pass $pass" w-big; looks "default branch's build, pass $pass" w-small; done
fi
if [ "$1" = "proto" ]; then
  $S/rig/host.sh d stop > /dev/null 2>&1
  export EH=$S/proto-payload/payload/bin/eidnara-host
  digest=$(head -c -1 $S/proto-payload/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
  $S/rig/host.sh d start --payload-dir $S/proto-payload --payload-manifest-digest $digest < /dev/null > $OUT/start-proto.txt 2>&1
  sleep 3
  for pass in 1 2; do looks "prototype, pass $pass" w-big; looks "prototype, pass $pass" w-small; done
  LOG=$OUT/cost-acts.log $S/rig/t.sh C04 "second, prototype" "host workspace show --workspace w-big"
fi
