#!/bin/bash
# A plain client of the tool mode, for comparison with what a harness hands its model: bash plain.sh <dir> <versions> <call-json>...
# Prints each answer line of the server as it came, then the server's log.
source /data/tsw/tmp/h245.N53wAB/rig/claude-env.sh
dir=$1; versions=$2; shift 2
bind='{"request_id":"launch","versions":'"$versions"',"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"'"$dir"'","existing_project":true}'
{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h245-plain","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  id=2
  for call in "$@"; do printf '{"jsonrpc":"2.0","id":%d,"method":"tools/call","params":%s}\n' "$id" "$call"; id=$((id+1)); sleep 0.3; done
  sleep 1
} | XDG_DATA_HOME=/data/tsw/tmp/h245.N53wAB/d/base timeout 30 /data/tsw/tmp/h245.N53wAB/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway --tools "$bind" 2> /data/tsw/tmp/h245.N53wAB/out/plain-last.err
echo "exit=$?"; echo "-- log:"; cat /data/tsw/tmp/h245.N53wAB/out/plain-last.err
