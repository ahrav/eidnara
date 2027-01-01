#!/bin/bash
# run-gw-reach.sh <label> <binary> <data root> <home> <cfg> [VAR=value ...]
# One gateway, a Bind of version 2 for the workspace ws-a that lists the alias `team` and the operation `reach`,
# then a `reach` that names the workspace ws-b for the alias, then a Find of both sources.
set -u
SCR=$(cat ~/research/outside/scratch-path.txt)
label=$1; bin=$2; root=$3; home=$4; cfg=$5; shift 5
cd "$SCR"
rm -f "gw-$label.in"; mkfifo "gw-$label.in"
env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" "$bin" gateway < "gw-$label.in" > "logs/gw-$label.out" 2> "logs/gw-$label.err" &
pid=$!
exec 7> "gw-$label.in"
printf '%s\n' '{"bind":{"request_id":"b1","versions":[2],"workspace":"ws-a","principal":"alice","host_session":"hs-1","sources":["memory","team"],"operations":["find","read","reach"]}}' >&7
sleep 2
handle=$(head -1 "logs/gw-$label.out" | jq -r '.handle // empty')
echo "[$label] bind: $(head -1 "logs/gw-$label.out" | jq -c 'del(.handle) | {version, scope, refusal: (.refusal // null)}')"
printf '{"reach":{"request_id":"h1","handle":"%s","sources":[{"source":"team","workspace":"ws-b"}]}}\n' "$handle" >&7
sleep 3
echo "[$label] reach: $(sed -n 2p "logs/gw-$label.out" | cut -c1-300)"
printf '{"find":{"request_id":"f1","handle":"%s","query":"h520 marker","sources":["memory","team"],"limit":4,"deadline_ms":2000}}\n' "$handle" >&7
sleep 2
echo "[$label] find: $(sed -n 3p "logs/gw-$label.out" | jq -c '{request_id, results: (.results|length), sources: .sources}' 2>/dev/null || sed -n 3p "logs/gw-$label.out" | cut -c1-300)"
exec 7>&-
wait "$pid"; echo "[$label] exit status $?"
sed -E 's/"handle":"[^"]*"/"handle":"<handle>"/g' "logs/gw-$label.err" | cut -c1-260
