#!/bin/bash
# seat h714: a Bind of version 1 that lists write, then a write of memory under its handle, on one gateway
host=$1
coproc G { "$host" gateway 2> v1-write.err; }
printf '%s\n' '{"bind":{"request_id":"b1","versions":[1],"workspace":"h714-v1-write","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read","write"]}}' >&"${G[1]}"
read -r bound <&"${G[0]}"
printf '%s\n' "$bound"
handle=$(printf '%s' "$bound" | jq -r .handle)
printf '%s\n' '{"write":{"request_id":"w1","handle":"'"$handle"'","source":"memory","write_id":"h714-w-1","deadline_ms":1000,"put":{"content":{"category":"FACT","summary":"the tide table hangs by the door","rationale":""}}}}' >&"${G[1]}"
read -r answer <&"${G[0]}"
printf '%s\n' "$answer"
exec {G[1]}>&-
wait "$G_PID"
cat v1-write.err
