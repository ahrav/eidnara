#!/bin/bash
# unfit.sh: one answer line that is well formed and does not fit the request it answers, through two clients:
# the tag's filter over the contract crate's client (examples/client_filter.rs) and this seat's filter.ts.
# The Find asks one source, `memory`, at a limit of 2; the Read asks the key `k` at revision 1.
# usage: unfit.sh <client_filter> <directory that holds client/ and diff/>
REF=$1; D=$2
B='{"bind":{"request_id":"b-1","versions":[1],"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]}}'
F='{"find":{"request_id":"f-1","handle":"h","query":"harbor","sources":["memory"],"limit":2,"deadline_ms":500}}'
R='{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":1,"deadline_ms":500}}'
res() { printf '{"source":"%s","key":"%s","revision":1}' "$1" "$2"; }
REP='{"source":"memory","outcome":"complete","freshness":"current"}'
run() { # $1 = name, $2 = answer line, $3 = request line
  echo "== $1"
  echo "-- the tag's filter over the contract crate's client:"
  printf '%s\n' "$B" "$3" | FAKE_ANSWER="$2" "$REF" bun run "$D/diff/fake-gateway.ts" 2>/dev/null | tail -1 | cut -c1-260
  echo "-- filter.ts:"
  printf '%s\n' "$B" "$3" | FAKE_ANSWER="$2" bun run "$D/client/filter.ts" bun run "$D/diff/fake-gateway.ts" 2>/dev/null | tail -1 | cut -c1-260
}
run "three results at a limit of 2" '{"request_id":ID,"results":['"$(res memory a),$(res memory b),$(res memory c)"'],"sources":['"$REP"']}' "$F"
run "a result of a source the Find did not ask" '{"request_id":ID,"results":['"$(res other a)"'],"sources":['"$REP"']}' "$F"
run "no report for the source asked" '{"request_id":ID,"results":[],"sources":[]}' "$F"
run "a report for another source alone" '{"request_id":ID,"results":[],"sources":[{"source":"other","outcome":"complete","freshness":"current"}]}' "$F"
run "two reports for the one source asked" '{"request_id":ID,"results":[],"sources":['"$REP"',{"source":"memory","outcome":"denied"}]}' "$F"
run "the same result twice" '{"request_id":ID,"results":['"$(res memory a),$(res memory a)"'],"sources":['"$REP"']}' "$F"
run "a result beside a report that says unavailable" '{"request_id":ID,"results":['"$(res memory a)"'],"sources":[{"source":"memory","outcome":"unavailable"}]}' "$F"
run "content at another revision than the one asked" '{"request_id":ID,"outcome":"content","revision":7,"content":{"category":"FACT","summary":"s","rationale":""},"provenance":{"source_kind":"a","lineage":"l","scope":"workspace"}}' "$R"
run "changed to the pair that was asked" '{"request_id":ID,"outcome":"changed","key":"k","revision":1}' "$R"
