#!/usr/bin/env bash
# ask.sh <who> <bind line> <query>: one gateway of build <who>, a Bind and a Find of `memory` on it.
room=${H620_ROOM:?the room that holds c1 and c2}
who=$1
if [ "$who" = 1 ]; then bin="$room/c1/build/payload/bin/eidnara-host"; else bin=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; fi
c="$room/c$who"
coproc GW { env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$bin" gateway 2>/dev/null; }
printf '%s\n' "$2" >&"${GW[1]}"
read -r -t 20 answer <&"${GW[0]}"
handle=$(echo "$answer" | grep -o '"handle":"[0-9a-f]*"' | cut -d'"' -f4)
found=""
if [ -n "$handle" ]; then
  printf '{"find":{"request_id":"f-1","handle":"%s","query":"%s","sources":["memory"],"limit":4,"deadline_ms":3000}}\n' "$handle" "$3" >&"${GW[1]}"
  read -r -t 20 found <&"${GW[0]}"
fi
eval "exec ${GW[1]}>&-"
wait "$GW_PID" 2>/dev/null
echo "bind: $(echo "$answer" | sed 's/"handle":"[0-9a-f]*"/"handle":"…"/' | cut -c1-220)"
echo "find: $found"
