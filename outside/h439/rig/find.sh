#!/bin/bash
# find.sh <root> <ws> <dir or -> <query> [principal] [versions]: one gateway of the installed build, one Bind and one
# Find of it; prints the Find's outcome word of `memory` and how many results it names (seat h439). FULL=1 prints the answer.
S=$(cat ~/research/outside/scratch-path.txt)
root=$1; ws=$2; dir=$3; q=$4; who=${5:-h439-host}; ver=${6:-1}
G=$(mktemp -d $S/t/gw.XXXXXX); mkfifo $G/in
$S/rig/host.sh $root gateway < $G/in > $G/out 2> $G/err &
gw=$!
exec 9> $G/in
if [ "$dir" = "-" ]; then where=""; else where=",\"directory\":\"$dir\",\"existing_project\":true"; fi
echo "{\"bind\":{\"request_id\":\"b-1\",\"versions\":[$ver],\"workspace\":\"$ws\",\"principal\":\"$who\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]$where}}" >&9
for i in $(seq 1 100); do [ -s $G/out ] && break; sleep 0.1; done
h=$(head -1 $G/out | jq -r '.handle // empty')
echo "{\"find\":{\"request_id\":\"f-1\",\"handle\":\"$h\",\"query\":\"$q\",\"sources\":[\"memory\"],\"limit\":32,\"deadline_ms\":5000}}" >&9
for i in $(seq 1 100); do [ "$(wc -l < $G/out)" -ge 2 ] && break; sleep 0.1; done
exec 9>&-
wait $gw
a=$(sed -n 2p $G/out)
[ -n "$FULL" ] && { head -1 $G/out | cut -c1-600; echo "$a" | cut -c1-${FULL}000; }
n=$(echo "$a" | jq -r '[.results // [] | .[]] | length' 2>/dev/null)
o=$(echo "$a" | jq -c '[.coverage // .sources // .refusal // .outcome]' 2>/dev/null | cut -c1-200)
echo "find $ws: results=$n $o"
rm -rf $G
