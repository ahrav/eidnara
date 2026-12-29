#!/bin/bash
# How long OpenCode's server takes to listen on a fresh home and data root, and what its log names meanwhile.
S=/data/tsw/tmp/h288.RugW
cd $S/w/probe
env -i HOME=$S/hl-probe PATH=/opt/node/line-24/bin:$S/i-rel/node_modules/.bin:$S/h/g/bin:/usr/bin:/bin TERM=xterm-256color XDG_DATA_HOME=$S/d/probe TMPDIR=$S/t AWS_ACCESS_KEY_ID=AKIDH288SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h288/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:18301 NODE_EXTRA_CA_CERTS=$S/peer-a/cert.pem opencode serve --port 0 --hostname 127.0.0.1 --print-logs > $S/w/probe/serve.log 2>&1 &
pid=$!
t0=$(date +%s.%N)
for i in $(seq 1 1500); do grep -q 'listening on' $S/w/probe/serve.log && break; sleep 0.1; done
echo "listening after $(echo "$(date +%s.%N) - $t0" | bc) s"
url=$(grep -o 'http://127.0.0.1:[0-9]*' $S/w/probe/serve.log | head -1)
t1=$(date +%s.%N)
curl -s -m 200 -X POST -H 'content-type: application/json' -d '{}' $url/session | cut -c1-120
echo; echo "session after $(echo "$(date +%s.%N) - $t1" | bc) s"
kill $pid
