#!/bin/bash
# find.sh <root> <workspace> <query>: one gateway of the build, one Bind and one Find of it, both answers (seat h407).
S=/data/tsw/tmp/h407.idhBxC
root=$1; ws=$2; q=$3; G=$S/t/gw; rm -rf $G; mkdir -p $G; mkfifo $G/in
$S/rig/host.sh $root gateway < $G/in > $G/out 2> $G/err &
gw=$!
exec 9> $G/in
echo "{\"bind\":{\"request_id\":\"b-1\",\"versions\":[1],\"workspace\":\"$ws\",\"principal\":\"h407-host\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}}" >&9
for i in $(seq 1 100); do [ -s $G/out ] && break; sleep 0.1; done
h=$(head -1 $G/out | jq -r '.handle // empty')
echo "{\"find\":{\"request_id\":\"f-1\",\"handle\":\"$h\",\"query\":\"$q\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}" >&9
for i in $(seq 1 100); do [ "$(wc -l < $G/out)" -ge 2 ] && break; sleep 0.1; done
exec 9>&-
wait $gw
echo "$ws: $(sed -n 2p $G/out | cut -c1-700)"
