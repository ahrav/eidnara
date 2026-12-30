#!/bin/bash
# h343 case c9: a record whose words are the erase's own marker; its put sent again behind its erase.
. "$(dirname "$0")/lib.sh"
case_begin c9
ST='{"workspace":"ws-a","existing_project":false,"write":{"put":{"name":"marker","memory":{"category":"FACT","summary":"[redacted:operator]","rationale":"","source_kind":"user","lineage":"eidnara_memory"}}}}'
ST2='{"workspace":"ws-a","existing_project":false,"write":{"put":{"name":"plain","memory":{"category":"FACT","summary":"quorblax twin the harbor opens at six","rationale":"vexillomancy says so","source_kind":"user","lineage":"eidnara_memory"}}}}'
seed "$ST"; M=$OID
seed "$ST2"; P=$OID
wait_published 3
dump "before"
until_done erase-record --workspace ws-a --key "$M" --operator h343
until_done erase-record --workspace ws-a --key "$P" --operator h343
dump "both erased"
say "== the put of the plain record sent again behind its erase"
say "$(host gateway --seed "$ST2" 2>&1)"
say "== the put of the marker record sent again behind its erase"
say "$(host gateway --seed "$ST" 2>&1)"
dump "behind the two resends"
show --workspace ws-a
restart
say "== behind a restart, the marker record's put once more"
say "$(host gateway --seed "$ST" 2>&1)"
show --workspace ws-a
case_end
