#!/bin/bash
# A plain client of the tool mode (seat h352): bash plain.sh <eidnara-host> <versions> <principal> [<call-json>...]
# OPENING=<chars> sets the prototype's EIDNARA_TOOLS_OPENING_CHARS for the server alone, and FROM=block its
# EIDNARA_TOOLS_OPENING_FROM.
# Sends initialize, the initialized notice and each call; prints each line the server wrote, then its log.
source /data/tsw/tmp/h352.c4lbc3/rig/env.sh
bin=$1; versions=$2; principal=$3; shift 3
dir=${PROJ:-$S/proj}
bind='{"request_id":"launch","versions":'"$versions"',"workspace":"ws-1","principal":"'"$principal"'","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"'"$dir"'","existing_project":true}'
{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h352-plain","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  id=2
  for call in "$@"; do printf '{"jsonrpc":"2.0","id":%d,"method":"tools/call","params":%s}\n' "$id" "$call"; id=$((id+1)); sleep 0.2; done
  sleep 0.5
} | timeout 30 env ${OPENING:+EIDNARA_TOOLS_OPENING_CHARS=$OPENING} ${FROM:+EIDNARA_TOOLS_OPENING_FROM=$FROM} "$bin" gateway --tools "$bind" ${EXTRA:-} 2> $S/out/plain-last.err
echo "exit=$?"; echo "-- log:"; cat $S/out/plain-last.err
