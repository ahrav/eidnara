#!/bin/bash
# A plain client of the tool mode (after h245's): bash plain.sh <bind-json> <call-json>...
# Prints each answer line of the server as it came, then the server's log on standard error.
source /data/tsw/tmp/h509.sBC2w0/rig/claude-env.sh
bind=$1; shift; export XDG_DATA_HOME=${H509_DATA_ROOT:-$XDG_DATA_HOME}; err=${PLAIN_ERR:-$S/out/plain-last.err}
{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h509-plain","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  id=2
  for call in "$@"; do printf '{"jsonrpc":"2.0","id":%d,"method":"tools/call","params":%s}\n' "$id" "$call"; id=$((id+1)); sleep 0.3; done
  sleep ${PLAIN_TAIL:-1}
} | timeout 30 $S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway --tools "$bind" 2> $err
echo "exit=$?"; echo "-- log:"; cat $err
