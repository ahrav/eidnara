#!/bin/bash
# run-scale.sh NAME N MAXFINDS: fills <S>/<NAME>a with N records, walks it twice without the descent, then moves it
# into <S>/<NAME>b with the descent under a budget of MAXFINDS Finds. Seat h181.
S=$(cat /data/tsw/tmp/h181-scratch.path)
source ~/research/outside/env.sh
cd ~/research/outside/tools
name=$1; n=$2; max=$3; out=~/research/outside/scale
bind='{"workspace": "ws-scale", "principal": "p-one", "host_session": "HS"}'
echo "== fill $name $n"; bun fillgen.ts $S/${name}a/d $S/bin/eidnara-host-write $n 181 | tee $out/$name.fill.json
for rep in 1 2; do
cat > $out/$name.walk-nodescent.$rep.config.json <<EOC
{"src": {"dataRoot": "$S/${name}a/d", "bin": "$S/bin/eidnara-host-tip", "versions": [1], "bind": ${bind/HS/w$rep}}, "walk": {"sweep": true, "descend": false}}
EOC
echo "== walk without descent, run $rep"; bun move.ts $out/$name.walk-nodescent.$rep.config.json $out/$name.walk-nodescent.$rep.json
done
cat > $out/$name.move.config.json <<EOC
{"src": {"dataRoot": "$S/${name}a/d", "bin": "$S/bin/eidnara-host-tip", "versions": [1], "bind": ${bind/HS/mv}}, "dst": {"dataRoot": "$S/${name}b/d", "bin": "$S/bin/eidnara-host-write", "bind": ${bind/HS/mv}}, "walk": {"sweep": true, "descend": true, "maxFinds": $max}, "writeIds": "derived"}
EOC
echo "== move with descent, budget $max"; bun move.ts $out/$name.move.config.json $out/$name.move.json
echo "== done $name $(date -u +%H:%M:%S)"
