#!/bin/sh
# Seat h484: what an agent with a shell as the daemon's user can do, which no protocol class keeps it from: it starts
# a server of the tool mode itself and speaks the person's request to it. The limit of the prototype, by one run.
S=/data/tsw/tmp/h484.vQjcgy
bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-cc","principal":"me","host_session":"tools-shell","sources":["memory"],"operations":["find","read","write"],"directory":"'"$S"'/proj","existing_project":true}'
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"an-agents-shell","version":"0"}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"prompts/get","params":{"name":"remember","arguments":{"text":"The agent wrote this through a shell and not the person (elderfen-shell)."}}}' |
  XDG_DATA_HOME="$S/d2" "$S/bin/eidnara-host-p4" gateway --tools "$bind" 2>/dev/null | cut -c1-200
