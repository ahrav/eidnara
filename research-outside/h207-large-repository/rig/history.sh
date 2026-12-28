#!/bin/bash
# Seat h207: the time of `git rev-list --max-parents=0 HEAD` (the plugins' project identity) by the count of commits.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h207.6BKA4e
mkdir -p $S/hist
for n in 10000 100000 1000000 3000000; do
  r=$S/hist/h$n
  if [ ! -d $r ]; then
    git init -q -b main $r
    ( cd /home/tsw/research/outside/rig && bun mkhistory.ts $n > $S/hist/stream-$n.txt )
    git -C $r fast-import --quiet < $S/hist/stream-$n.txt
    rm -f $S/hist/stream-$n.txt
    git -C $r reset -q --hard main
  fi
  echo "== $n commits: $(git -C $r rev-list --count HEAD) counted; .git $(du -sm $r/.git | cut -f1) MB; packs $(ls $r/.git/objects/pack/*.pack | wc -l)"
  for i in 1 2 3 4 5; do
    /usr/bin/time -f "as imported: %e s wall, %U user, %S sys, %M kB" git -C $r rev-list --max-parents=0 HEAD > /dev/null
  done
done
echo HISTORY-DONE
