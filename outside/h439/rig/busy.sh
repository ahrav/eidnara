#!/bin/bash
# busy.sh: an erase one second behind another write, on a fresh data root d of the installed build (seat h439). Eight
# times: 60 s of quiet, one seed into another workspace, then the erase of a memory that was seeded at the start; where
# the erase answers pending, the same line once more 3 s later. One line each in out/acts-busy.log.
S=$(cat ~/research/outside/scratch-path.txt)
cd $S || exit 1
mkdir -p d cfg-d p; chmod 700 d
ROOT=d LOG=$S/out/acts-busy-start.log $S/rig/t.sh D00 "eidnara daemon start | head -1" > /dev/null; sleep 3
for i in 1 2 3 4 5 6 7 8; do SEEDLOG=$S/out/seed-d.log $S/rig/seed.sh d w-busy - put busy-$i FACT "zqbusy$i the harbor of busy opens at $i" > /dev/null; done
one() {
  key=$(grep " w-busy put busy-$1 " out/seed-d.log | grep -o 'mem_[0-9a-f]*')
  t0=$(date +%s%N); out=$($S/rig/host.sh d workspace erase-record --workspace w-busy --key $key --operator opr-h439 2>/dev/null); rc=$?; t1=$(date +%s%N)
  echo "busy-$1 $2: start $(date -u -d @$((t0/1000000000)) +%H:%M:%S) wall $(( (t1-t0)/1000000 )) ms exit $rc $out" >> out/acts-busy.log
  case "$out" in *pending*) return 1;; esac
}
for i in 1 2 3 4 5 6 7 8; do
  sleep 60
  SEEDLOG=$S/out/seed-d.log $S/rig/seed.sh d w-other - put other-$i FACT "zqother$i the harbor of other opens at $i" > /dev/null
  sleep 1
  if ! one $i "one second behind a seed, 60 s of quiet before it"; then sleep 3; one $i "the same line 3 s later"; fi
done
ROOT=d LOG=$S/out/acts-busy-start.log $S/rig/t.sh D99 "eidnara daemon stop | head -1" > /dev/null
echo done >> out/acts-busy.log
