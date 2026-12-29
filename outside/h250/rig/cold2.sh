#!/bin/bash
# Seat h250: cold first starts of one lane: a fresh data root and repository each, one typed rule, then the status.
# usage: cold.sh <cond> <rounds> <tag>
S=$(cat /home/tsw/research/outside/scratch-path.txt); n=$1; C=$S/c/$n
for i in $(seq 1 $2); do
  l=$n-cold$3$i; D=$C/cold/$3$i; P=$C/home/proj/cold$3$i; mkdir -p -m 700 $D; mkdir -p $P
  (cd $P && git init -q -b main . && echo "# $l" > README.md && git add -A && git -c user.name=h250 -c user.email=h250@example.invalid commit -qm first)
  (source $C/env.sh; source $C/env-model.sh; export NO_PROXY=127.0.0.1,localhost XDG_DATA_HOME=$D; cd $S/rig
   H250_WAIT_MS=8000 timeout 200 bun session.ts pi $l $P $C/peer 'We deploy from the release branch.' '/eidnara-status' 'Thank you, that is all for now.' '/eidnara-status' > /dev/null 2>&1
   cd $C/inst; eidnara daemon stop > /dev/null 2>&1)
  echo "$l stored=$(grep -h -o '^- Memories: [0-9]*' $C/sessions/$l.txt | tr '\n' ' ') waits=$(grep -h -m1 -o '[0-9]* messages* waits* to be read' $C/sessions/$l.txt) kernel_unavailable=$(grep -c 'preparation failed: kernel_unavailable' $D/.eidnara-coordination/eidnara.log)" >> $S/probe/cold.$3.txt
done
echo "lane $n done" >> $S/probe/cold.$3.txt
