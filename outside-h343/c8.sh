#!/bin/bash
# h343 case c8: one reader holds the same words under two grants, its own workspace and a reach into a second.
. "$(dirname "$0")/lib.sh"
reader() { # reader <label> <own> <other> <own key> <other key> [end]
  say "[$(now)] READER $1: bound to $2, alias team -> $3"
  ask "{\"request_id\":\"b\",\"versions\":[2],\"workspace\":\"$2\",\"principal\":\"p-1\",\"host_session\":\"s-1\",\"sources\":[\"memory\",\"team\"],\"operations\":[\"find\",\"read\",\"reach\",\"end\"]}" <<REQ | grep ANS
{"reach":{"request_id":"h","handle":"@H","sources":[{"source":"team","workspace":"$3"}]}}
{"find":{"request_id":"f1","handle":"@H","query":"quorblax","sources":["memory","team"],"limit":8,"deadline_ms":4000}}
{"read":{"request_id":"r-own","handle":"@H","source":"memory","key":"$4","revision":1,"deadline_ms":4000}}
{"read":{"request_id":"r-team","handle":"@H","source":"team","key":"$5","revision":1,"deadline_ms":4000}}
{"read":{"request_id":"r-cross","handle":"@H","source":"memory","key":"$5","revision":1,"deadline_ms":4000}}
{"end":{"request_id":"e","handle":"@H","source":"team"}}
{"find":{"request_id":"f2","handle":"@H","query":"quorblax","sources":["memory","team"],"limit":8,"deadline_ms":4000}}
{"read":{"request_id":"r-team-ended","handle":"@H","source":"team","key":"$5","revision":1,"deadline_ms":4000}}
REQ
}
case_begin c8
put ws-a twin; A=$OID; put ws-b twin; B=$OID
wait_published 4
reader "both twins stand" ws-a ws-b "$A" "$B"
say "== act: the reader's own workspace erases its record"
until_done erase-record --workspace ws-a --key "$A" --operator h343
reader "behind the erase of the own twin" ws-a ws-b "$A" "$B"
restart
reader "behind a restart" ws-a ws-b "$A" "$B"
say "== act: the reached workspace erases its record"
until_done erase-record --workspace ws-b --key "$B" --operator h343
reader "behind the erase of the reached twin" ws-a ws-b "$A" "$B"
dump "at the end"
case_end
