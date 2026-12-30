#!/bin/bash
# h343 gateway client: one gateway process, one Bind, then the requests given on standard input, one JSON line each.
# usage: gw.sh <root> '<bind object without the "bind" wrapper>' < requests
# In each request line the word @H is replaced by the handle that Bind answered. Every answer is printed as it came.
S=${H343_SCRATCH:-/data/tsw/tmp/h343.BxVxQW}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root="$1"; bind="$2"
coproc GW { "$HERE/host.sh" "$root" gateway 2>"$S/gw.stderr"; }
exec 3>&"${GW[1]}" 4<&"${GW[0]}"
printf '%s\n' "{\"bind\":$bind}" >&3
IFS= read -r -t 20 answer <&4 || { echo "gw: no answer to bind"; cat "$S/gw.stderr"; exit 3; }
printf 'BIND %s\n' "$answer"
handle=$(printf '%s' "$answer" | jq -r '.handle // empty')
while IFS= read -r line; do
  [ -z "$line" ] && continue
  line=${line//@H/$handle}
  printf '%s\n' "$line" >&3
  if IFS= read -r -t 20 answer <&4; then printf 'ANS  %s\n' "$answer"; else echo "gw: no answer within 20 s to: $line"; break; fi
done
exec 3>&-
eval "exec ${GW[1]}>&-" 2>/dev/null
wait "$GW_PID" 2>/dev/null
exit 0
