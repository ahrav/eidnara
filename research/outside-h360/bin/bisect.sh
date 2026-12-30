#!/usr/bin/env bash
# bisect.sh REQUESTFILE: the request is a Find that the gateway refuses for one of its candidates. The answer and the
# log name no entry, so this host halves the list until one candidate is left, and counts the Finds it sent.
set -u
. /data/tsw/tmp/h360.eVDwVg/bin/env.sh
req=$1; out=$S/out/bisect; mkdir -p "$out"
coproc GW { host gateway 2> "$out/gateway.err"; }
wfd=${GW[1]}; rfd=${GW[0]}
printf '%s\n' '{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-h360","principal":"engineer","host_session":"bisect","sources":["host_records"],"operations":["find"]}}' >&"$wfd"
IFS= read -r bound <&"$rfd"; handle=$(printf '%s' "$bound" | jq -r .handle)
lo=0; hi=$(jq '.find.candidates|length' "$req"); sent=0; bytes=0
while [ $((hi-lo)) -gt 1 ]; do
  mid=$(( (lo+hi)/2 )); sent=$((sent+1))
  jq -c --arg h "$handle" --arg id "bis-$sent" --argjson lo $lo --argjson mid $mid '.find.handle=$h | .find.request_id=$id | .find.candidates |= .[$lo:$mid]' "$req" > "$out/line"
  bytes=$((bytes+$(wc -c < "$out/line")))
  cat "$out/line" >&"$wfd"; IFS= read -r answer <&"$rfd"
  if printf '%s' "$answer" | jq -e '.refusal' > /dev/null; then hi=$mid; verdict=refused; else lo=$mid; verdict=answered; fi
  printf 'Find %2d: entries %4d to %4d -> %s\n' "$sent" "$lo" "$hi" "$verdict"
done
eval "exec ${wfd}>&-"; wait "$GW_PID" 2>/dev/null
printf 'entry at fault: %d, found with %d further Finds of %d bytes together\n' "$lo" "$sent" "$bytes"
printf 'faults the log named on the way: '; grep -o '"fault":{[^}]*}' "$out/gateway.err" | sort | uniq -c | tr '\n' ' '; echo
