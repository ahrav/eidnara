#!/bin/bash
# oob.sh: one answer line of a provider at fault, a value of its type outside its bound, through two clients:
# the tag's own filter over the contract crate's client (examples/client_filter.rs) and this seat's filter.ts.
# usage: oob.sh <client_filter> <directory that holds client/ and diff/>
REF=$1; D=$2
B='{"bind":{"request_id":"b-1","versions":[1],"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]}}'
F='{"find":{"request_id":"f-1","handle":"h","query":"harbor","sources":["memory"],"limit":3,"deadline_ms":500}}'
R='{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":1,"deadline_ms":500}}'
K513=$(head -c 513 /dev/zero | tr '\0' a)
REP='"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]'
run() { # $1 = name, $2 = answer line, $3 = request line
  echo "== $1"
  echo "-- the tag's filter over the contract crate's client:"
  printf '%s\n' "$B" "$3" | FAKE_ANSWER="$2" "$REF" bun run "$D/diff/fake-gateway.ts" 2>/dev/null | tail -1 | cut -c1-180
  echo "-- filter.ts:"
  printf '%s\n' "$B" "$3" | FAKE_ANSWER="$2" bun run "$D/client/filter.ts" bun run "$D/diff/fake-gateway.ts" 2>/dev/null | tail -1 | cut -c1-180
}
run "a result whose key holds 513 bytes" '{"request_id":ID,"results":[{"source":"memory","key":"'"$K513"'","revision":1}],'"$REP"'}' "$F"
run "a result whose key is empty" '{"request_id":ID,"results":[{"source":"memory","key":"","revision":1}],'"$REP"'}' "$F"
run "a result whose revision is 2^53+1" '{"request_id":ID,"results":[{"source":"memory","key":"k","revision":9007199254740993}],'"$REP"'}' "$F"
run "a Read answered changed, to an empty key" '{"request_id":ID,"outcome":"changed","key":"","revision":2}' "$R"
run "a Read answered changed, to revision 2^64-1" '{"request_id":ID,"outcome":"changed","key":"k","revision":18446744073709551615}' "$R"
