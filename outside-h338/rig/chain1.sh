#!/bin/bash
# The measuring runs of seat h338, one behind another so that no two share the cores.
export PATH=/opt/node/line-24/bin:$PATH
SCR=/data/tsw/tmp/h338.uGLxpp
cd $SCR/rig
restart() { # restart <root> <build>
    ./host.sh "$1" stop > /dev/null
    H338_BUILD=$2 ./host.sh "$1" start --payload-dir $SCR/$2 --payload-manifest-digest "$(cat digest-$2.txt)" < /dev/null | cut -c1-100
}
step() { echo "== $(date -u +%H:%M:%S) $*"; }
step matrix personal; bun matrix.ts personal near equal > $SCR/out/run-pers-3.log 2> $SCR/out/run-pers-3.err
step matrix project; bun matrix.ts project empty near equal retired expired > $SCR/out/run-proj-1.log 2> $SCR/out/run-proj-1.err
D10="5000 100 80 60 50 45 40 35 30 20 10 5"
step slow 10k tip; restart big build; H338_BUILD=build bun slow.ts big keep 10000 tip-b $D10 > $SCR/out/slow-10k-tip.log 2> $SCR/out/slow-10k-tip.err
step slow 10k B; restart big build-proto-b; H338_BUILD=build-proto-b bun slow.ts big keep 10000 ruleB $D10 > $SCR/out/slow-10k-ruleB.log 2> $SCR/out/slow-10k-ruleB.err
step slow 10k A; restart big build-proto; H338_BUILD=build-proto bun slow.ts big keep 10000 ruleA $D10 > $SCR/out/slow-10k-ruleA.log 2> $SCR/out/slow-10k-ruleA.err
./host.sh big stop > /dev/null; rm -rf $SCR/big
D50="5000 1000 500 300 250 200 150 100 50"
step build 50k; H338_BUILD=build bun slow.ts big50 build 50000 tip-50k $D50 > $SCR/out/slow-50k-tip.log 2> $SCR/out/slow-50k-tip.err
step slow 50k B; restart big50 build-proto-b; H338_BUILD=build-proto-b bun slow.ts big50 keep 50000 ruleB-50k $D50 > $SCR/out/slow-50k-ruleB.log 2> $SCR/out/slow-50k-ruleB.err
step slow 50k A; restart big50 build-proto; H338_BUILD=build-proto bun slow.ts big50 keep 50000 ruleA-50k $D50 > $SCR/out/slow-50k-ruleA.log 2> $SCR/out/slow-50k-ruleA.err
step done
