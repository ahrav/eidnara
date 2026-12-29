#!/bin/bash
# collect.sh: gathers the evidence of seat h232's labs from the scratch directory into ~/research/outside/evidence
S=/data/tsw/tmp/h232.s3sLaR
E=/home/tsw/research/outside/evidence
mkdir -p $E/cells $E/scans $E/readers $E/lab-out $E/logs $E/model-requests $E/tables $E/tests $E/runs $E/states
cp $S/cells/*.json $E/cells/
cp $S/scans/*.json $E/scans/
cp $S/readers/*.json $E/readers/
cp $S/needles.json $S/needles-n.json $E/ 2>/dev/null
cp $S/table-*.md $E/tables/ 2>/dev/null
cp $S/test-*.log $E/tests/ 2>/dev/null
cp $S/rows-r1.json $E/rows-day.json
declare -A ROOT=( [a]=r1 [z]=r22 [b]=r2 [c]=r3 [d]=r4 [d2]=r13 [d4]=r14 [d5]=r20 [d6]=r21 [d7]=r37 [e1]=r5 [e2]=r6 [e3]=r7 [e4]=r8 [e5]=r9 [e6]=r12 [f1]=r10 [f2]=r11 [f3]=r15 [f4]=r16 [f5]=r17 [f6]=r18 [f7]=r19 [f8]=r23 [f9]=r24 [f10]=r25 [f11]=r26 [f12]=r27 [g1]=r28 [g2]=r29 [g3]=r30 [n]=r31 [zn]=r32 [e1n]=r33 [e5n]=r34 [bn]=r35 [e3n]=r36 [o1]=r40 [o2]=r41 [o3]=r42 [o4]=r43 [o5]=r44 [o6]=r45 )
for l in "${!ROOT[@]}"; do
  r=${ROOT[$l]}
  [ -d $S/lab-$l/out ] || continue
  mkdir -p $E/lab-out/$l
  cp $S/lab-$l/out/*.json $E/lab-out/$l/ 2>/dev/null
  [ -f $S/$r-stopped/eidnara/direct-host.log ] && cp $S/$r-stopped/eidnara/direct-host.log $E/logs/$l.direct-host.log
  [ -f $S/run-$l.log ] && cp $S/run-$l.log $E/runs/$l.log
  [ -s $S/model-requests-$l.jsonl ] && gzip -c $S/model-requests-$l.jsonl > $E/model-requests/$l.jsonl.gz
done
echo "$(ls $E/lab-out | wc -l) labs; $(du -sh $E | cut -f1)"
