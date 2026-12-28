#!/bin/bash
# run-scale-list.sh NAME SRCROOT WORKSPACE: walks <S>/<SRCROOT> workspace WORKSPACE twice by the `list` prototype, then
# moves it by `list`, Read and `write` into the workspace ws-scale-list of <S>/<NAME>b. Seat h181.
S=$(cat /data/tsw/tmp/h181-scratch.path)
source ~/research/outside/env.sh
cd ~/research/outside/tools
name=$1; srcroot=$2; ws=$3; out=~/research/outside/scale
for rep in 1 2; do
cat > $out/$name.list-walk.$rep.config.json <<EOC
{"src": {"dataRoot": "$S/$srcroot/d", "bin": "$S/bin/eidnara-host-list", "versions": [1], "bind": {"workspace": "$ws", "principal": "p-one", "host_session": "lw$rep"}}, "walk": {"list": true, "limit": 256}}
EOC
echo "== walk by list, run $rep"; bun move.ts $out/$name.list-walk.$rep.config.json $out/$name.list-walk.$rep.json
done
cat > $out/$name.list-move.config.json <<EOC
{"src": {"dataRoot": "$S/$srcroot/d", "bin": "$S/bin/eidnara-host-list", "versions": [1], "bind": {"workspace": "$ws", "principal": "p-one", "host_session": "lmv"}}, "dst": {"dataRoot": "$S/${name}b/d", "bin": "$S/bin/eidnara-host-list", "bind": {"workspace": "ws-scale-list", "principal": "p-one", "host_session": "lmv"}}, "walk": {"list": true, "limit": 256}, "writeIds": "derived"}
EOC
echo "== move by list"; bun move.ts $out/$name.list-move.config.json $out/$name.list-move.json
