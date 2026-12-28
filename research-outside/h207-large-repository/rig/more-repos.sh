#!/bin/bash
# Seat h207: two more made-up repositories. hd1m: a million commits whose first one holds README.md, ARCHITECTURE.md,
# STRUCTURE.md and docs/GUIDE.md, never changed since. refs: the 100 files with 200,000 packed tags.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
r=$S/tpl/hd1m
if [ ! -d $r ]; then
  git init -q -b main $r
  bun mkhistory.ts 1000000 --docs > $S/hist/stream-hd1m.txt
  git -C $r fast-import --quiet < $S/hist/stream-hd1m.txt
  rm -f $S/hist/stream-hd1m.txt
  git -C $r reset -q --hard main
  ( cd $r && ls ledger | sed 's#^#ledger/#' | head -200 | awk 'BEGIN{printf "["} {printf "%s\"%s\"", (NR>1?",":""), $0} END{print "]"}' ) > $S/tpl/hd1m.touch.json
fi
r=$S/tpl/refs
if [ ! -d $r ]; then
  cp -a $S/tpl/r100 $r
  head=$(git -C $r rev-parse HEAD)
  seq 1 200000 | sed "s#.*#create refs/tags/entry-& $head#" | git -C $r update-ref --stdin
  git -C $r pack-refs --all
  cp $S/tpl/r100.touch.json $S/tpl/refs.touch.json
fi
echo "hd1m: $(git -C $S/tpl/hd1m rev-list --count HEAD) commits, $(ls $S/tpl/hd1m | tr '\n' ' ')"
echo "refs: $(git -C $S/tpl/refs tag | wc -l) tags, packed-refs $(stat -c %s $S/tpl/refs/.git/packed-refs) bytes"
echo MORE-REPOS-DONE
