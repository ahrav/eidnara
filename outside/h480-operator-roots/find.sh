#!/bin/bash
# find.sh <who> <word>: what a tool-mode Find of the word answers under that launch (ws-1, unmapped), one line a result.
. ~/research/outside/h480/rig.sh
who="$1"; word="$2"
printf '%s\n%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h480","version":"0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"memory_find\",\"arguments\":{\"query\":\"$word\",\"sources\":[\"memory\"],\"limit\":5}}}" |
  as "$who" timeout 20 "$HOSTBIN" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}' 2>/dev/null | tail -1 |
  jq -c '.result.structuredContent | {outcome, results: [.results[]? | {key, summary: (.summary // .snippet // .title // null)}]}' 2>/dev/null
