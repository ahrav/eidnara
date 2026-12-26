#!/bin/bash
# rules.sh: the client rules, held by two clients in front of one gateway at fault: the tag's filter over the
# contract crate's client (examples/client_filter.rs) and this seat's filter.ts. Each request line is sent once
# the line before it has its answer, or after 1.5 s; each answer is printed with the time since the run's start.
# usage: rules.sh <client_filter> <directory that holds client/ and diff/>
REF=$1; D=$2
B='{"bind":{"request_id":"b-1","versions":[1],"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]}}'
F1='{"find":{"request_id":"f-1","handle":"h","query":"harbor","sources":["memory"],"limit":3,"deadline_ms":300}}'
R1='{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":1,"deadline_ms":300}}'
F2='{"find":{"request_id":"f-2","handle":"h","query":"harbor","sources":["memory"],"limit":3,"deadline_ms":300}}'
B2='{"bind":{"request_id":"b-2","versions":[1],"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]}}'
drive() { # the lines on stdin of the filter, 1.5 s apart, and the stamped answers
  local t0=$(date +%s%N)
  { for l in "$B" "$F1" "$R1" "$F2" "$B2" "$F2"; do printf '%s\n' "$l"; sleep 1.5; done; } | "$@" 2>/dev/null | while IFS= read -r a; do printf '  %5d ms  %s\n' $(( ($(date +%s%N) - t0) / 1000000 )) "$(printf '%s' "$a" | sed 's/"handle":"[^"]*"/"handle":"…"/' | cut -c1-150)"; done
  echo "  (the filter's status: ${PIPESTATUS[1]})"
}
for mode in silent wrong-id late twice die cut version; do
  echo "== $mode"
  echo "-- the tag's filter over the contract crate's client:"
  FAKE_MODE=$mode drive "$REF" bun run "$D/diff/fake-rules.ts"
  echo "-- filter.ts:"
  FAKE_MODE=$mode drive bun run "$D/client/filter.ts" bun run "$D/diff/fake-rules.ts"
done
