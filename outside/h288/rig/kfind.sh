#!/bin/bash
# kfind.sh <lane> <port> <count> <build>: a decision typed in Pi, every process of the person ended, `eidnara daemon start`,
# and at once the host task's start; prints the Find's answer line of each round.
S=/data/tsw/tmp/h288.RugW
lane=$1; port=$2; count=$3; build=${4:-tip}; base=h; [ "$build" = tip ] && base=h-tip
for n in $(seq 1 $count); do
  cell=kf-$lane$n
  $S/rig/mkhome.sh $cell $base >/dev/null; mkdir -p $S/w/$cell/repo
  (cd $S/w/$cell/repo && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h288 -c user.email=h288@example.invalid commit -qm first)
  listed=$(cd $S/rig && timeout 100 /usr/bin/bun say.ts $lane $port $cell i-$build pi $S/w/$cell/repo "We deploy from the release branch only." "/eidnara-memory-mark list" 2>&1 | grep -c 'block: User stated: We deploy from the release')
  $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
  started=$($S/rig/pe.sh $cell i-$build $port eidnara daemon start | head -1)
  found=$($S/rig/hostrun.sh $cell i-$build $S/w/$cell/repo 1 2>&1 | grep -e '"request_id":"c2"' -e 'host_task:' -e 'HALF' | grep -v '"event"' | tr '\n' ' ' | cut -c1-330)
  sleep 3; rm -f $S/w/$cell/task.state
  again=$($S/rig/hostrun.sh $cell i-$build $S/w/$cell/repo 1 2>&1 | grep -e 'host_task:' -e 'HALF' | tr '\n' ' ' | cut -c1-120)
  echo "$(date -u +%T) $cell listed=$listed [$started] FIRST: $found || 3 s LATER: $again"
  $S/rig/pe.sh $cell i-$build $port eidnara daemon stop >/dev/null 2>&1; $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
  rm -rf $S/d/$cell $S/hl-$cell $S/w/$cell
done
echo LANE-DONE
