#!/bin/bash
# read.sh <root> <ws> <key> <revision>: one gateway, one Bind and one Read; prints the Read's answer (seat h439).
S=$(cat ~/research/outside/scratch-path.txt)
root=$1; ws=$2; key=$3; rev=$4
G=$(mktemp -d $S/t/gw.XXXXXX); mkfifo $G/in
$S/rig/host.sh $root gateway < $G/in > $G/out 2> $G/err &
gw=$!
exec 9> $G/in
echo "{\"bind\":{\"request_id\":\"b-1\",\"versions\":[1],\"workspace\":\"$ws\",\"principal\":\"h439-host\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}}" >&9
for i in $(seq 1 100); do [ -s $G/out ] && break; sleep 0.1; done
h=$(head -1 $G/out | jq -r '.handle // empty')
echo "{\"read\":{\"request_id\":\"r-1\",\"handle\":\"$h\",\"source\":\"memory\",\"key\":\"$key\",\"revision\":$rev,\"deadline_ms\":5000}}" >&9
for i in $(seq 1 100); do [ "$(wc -l < $G/out)" -ge 2 ] && break; sleep 0.1; done
exec 9>&-
wait $gw
sed -n 2p $G/out
rm -rf $G
