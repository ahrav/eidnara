#!/bin/bash
# idle.sh: one erase behind 150 s in which the seat types nothing, four times, each on a memory seeded ahead of the
# first wait; then the same line once more where it answered pending (seat h439). One line each in out/acts-idle.log.
S=$(cat ~/research/outside/scratch-path.txt)
cd $S || exit 1
for i in 1 2 3 4; do $S/rig/seed.sh a w-idle - put idle-$i FACT "zqidle$i the harbor of idle opens at $i" > /dev/null; done
one() {
  key=$(grep " w-idle put idle-$1 " out/seed.log | grep -o 'mem_[0-9a-f]*')
  t0=$(date +%s%N); out=$($S/rig/host.sh a workspace erase-record --workspace w-idle --key $key --operator opr-h439 2>/dev/null); rc=$?; t1=$(date +%s%N)
  echo "idle-$1 $2: start $(date -u -d @$((t0/1000000000)) +%H:%M:%S) wall $(( (t1-t0)/1000000 )) ms exit $rc $out" >> out/acts-idle.log
  case "$out" in *pending*) return 1;; esac
}
for i in 1 2 3 4; do
  sleep 150
  if ! one $i "behind 150 s of quiet"; then sleep 3; one $i "the same line 3 s later"; fi
done
echo done >> out/acts-idle.log
