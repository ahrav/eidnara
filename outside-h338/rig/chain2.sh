#!/bin/bash
# A second run of the 50,000 store, the default branch and rule B, for the spread between two runs of one build.
export PATH=/opt/node/line-24/bin:$PATH
SCR=/data/tsw/tmp/h338.uGLxpp
cd $SCR/rig
restart() { ./host.sh "$1" stop > /dev/null; H338_BUILD=$2 ./host.sh "$1" start --payload-dir $SCR/$2 --payload-manifest-digest "$(cat digest-$2.txt)" < /dev/null | cut -c1-100; }
step() { echo "== $(date -u +%H:%M:%S) $*"; }
D50="5000 300 250 200 150 100 50"
step slow 50k tip again; restart big50 build; H338_BUILD=build bun slow.ts big50 keep 50000 tip-50k-2 $D50 > $SCR/out/slow-50k-tip-2.log 2> $SCR/out/slow-50k-tip-2.err
step slow 50k B again; restart big50 build-proto-b; H338_BUILD=build-proto-b bun slow.ts big50 keep 50000 ruleB-50k-2 $D50 > $SCR/out/slow-50k-ruleB-2.log 2> $SCR/out/slow-50k-ruleB-2.err
step done
