#!/usr/bin/env bash
# daemon-away.sh: one gateway bound to the seat's own daemon; a Find of pointers, then the daemon is stopped by its own
# command, then a Find of pointers alone, one of memory beside pointers, and one of pointers alone again.
set -u
. /data/tsw/tmp/h360.eVDwVg/bin/env.sh
out=$S/out/away; mkdir -p "$out"
coproc GW { host gateway 2> "$out/gateway.err"; }
wfd=${GW[1]}; rfd=${GW[0]}
say() { printf '%s\n' "$1" >&"$wfd"; IFS= read -r -t 20 answer <&"$rfd" || answer="(no answer within 20 s; the output ended)"; printf '%s -> %s\n' "$2" "$answer"; }
printf '%s\n' '{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-h360","principal":"engineer","host_session":"away","sources":["memory","host_records"],"operations":["find","read"]}}' >&"$wfd"
IFS= read -r bound <&"$rfd"; h=$(printf '%s' "$bound" | jq -r .handle)
C='"candidates":[{"source":"host_records","key":"wiki/12","revision":7,"fields":["harbor schedule"]}]'
say '{"find":{"request_id":"w1","handle":"'$h'","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,'"$C"'}}' 'w1 pointers alone, daemon running'
host stop | jq -c '{command,ok,state,reason}'
say '{"find":{"request_id":"w2","handle":"'$h'","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,'"$C"'}}' 'w2 pointers alone, daemon stopped'
say '{"find":{"request_id":"w3","handle":"'$h'","query":"harbor","sources":["memory","host_records"],"limit":5,"deadline_ms":2000,'"$C"'}}' 'w3 memory beside pointers, daemon stopped'
say '{"find":{"request_id":"w4","handle":"'$h'","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,'"$C"'}}' 'w4 pointers alone again'
eval "exec ${wfd}>&-"; wait "$GW_PID"; echo "gateway exit=$?"
cat "$out/gateway.err"
