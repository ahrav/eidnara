#!/bin/bash
# lines.sh: the contract's lines that change a binding (Bind, reach, end, write, capture) on one gateway of the tip,
# asked once, cut, and asked again. Prints each request and its answer as the gateway wrote them.
. "$HOME/research/outside/lib.sh"
R=$S/r3; W=$S/lines; mkdir -p "$W"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
host "$R" gateway --seed "$(put_stmt ws-9 t1 "the teamword rule")" > /dev/null
host "$R" gateway --seed "$(put_stmt ws-1 m1 "the ownword rule")" > /dev/null

# gw_start TAG: a gateway whose input is a pipe this shell holds open on fd 9 and whose output is a file.
gw_start() { G=$W/$1; rm -f "$G.in"; mkfifo "$G.in"; envrun "$R" "$H" gateway < "$G.in" > "$G.out" 2> "$G.err" & GPID=$!; exec 9> "$G.in"; NLINES=0; }
# ask LINE: writes the line and waits up to 5 s for one more answer line; prints both.
ask() {
  printf '%s\n' "$1" >&9; echo ">> $(printf '%s' "$1" | sed -E 's/"handle":"[0-9a-f]{64}"/"handle":"<handle>"/')"
  local i=0; while [ "$(wc -l < "$G.out")" -le "$NLINES" ]; do i=$((i+1)); [ $i -gt 100 ] && { echo "<< (no answer in 5 s)"; return 1; }; sleep 0.05; done
  NLINES=$((NLINES+1)); LAST=$(sed -n "${NLINES}p" "$G.out"); echo "<< $(printf '%s' "$LAST" | sed -E 's/"handle":"[0-9a-f]{64}"/"handle":"<handle>"/')"
}
gw_end() { exec 9>&-; wait "$GPID"; echo "gateway exit: $?"; }
BIND='{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-1","principal":"p-1","host_session":"s-1","sources":["memory","team"],"operations":["find","read","reach","end","write","capture"]}}'

echo "== A. each line once, then again, on one gateway"
gw_start a; ask "$BIND"; HD=$(printf '%s' "$LAST" | jq -r .handle)
ask "$BIND"
ask "$(printf '%s' "$BIND" | sed 's/b-1/b-2/')"
REACH='{"reach":{"request_id":"h-1","handle":"'$HD'","sources":[{"source":"team","workspace":"ws-9"}]}}'
ask "$REACH"; ask "$REACH"; ask "$(printf '%s' "$REACH" | sed 's/h-1/h-1b/')"
ask '{"find":{"request_id":"f-1","handle":"'$HD'","query":"teamword","sources":["team"],"limit":5,"deadline_ms":5000}}'
ask '{"write":{"request_id":"w-1","handle":"'$HD'","source":"memory","write_id":"wid-1","deadline_ms":5000,"put":{"content":{"category":"FACT","summary":"the writeword rule","rationale":""}}}}'
ask '{"write":{"request_id":"w-2","handle":"'$HD'","source":"memory","write_id":"wid-1","deadline_ms":5000,"put":{"content":{"category":"FACT","summary":"the writeword rule","rationale":""}}}}'
ask '{"capture":{"request_id":"c-1","handle":"'$HD'","source":"memory","deadline_ms":5000}}'
ENDS='{"end":{"request_id":"e-1","handle":"'$HD'","source":"team"}}'
ask "$ENDS"; ask "$ENDS"
ask '{"find":{"request_id":"f-2","handle":"'$HD'","query":"teamword","sources":["team"],"limit":5,"deadline_ms":5000}}'
ask "$(printf '%s' "$REACH" | sed 's/h-1/h-2/')"
ENDB='{"end":{"request_id":"e-2","handle":"'$HD'"}}'
ask "$ENDB"; ask "$ENDB"; ask "$BIND"
gw_end; echo "-- gateway log:"; cat "$G.err"

echo; echo "== B. the reach written and the input closed at once (the caller leaves; the output stays readable)"
gw_start b; ask "$BIND"; HD=$(printf '%s' "$LAST" | jq -r .handle)
printf '%s\n' '{"reach":{"request_id":"h-1","handle":"'$HD'","sources":[{"source":"team","workspace":"ws-9"}]}}' >&9; exec 9>&-; wait "$GPID"; echo "gateway exit: $?"; echo "output behind the input's end:"; sed -n '2,$p' "$G.out"; echo "-- gateway log:"; cat "$G.err"

echo; echo "== C. Bind written, the gateway's output closed before the answer (a reader that left)"
G=$W/c; ( printf '%s\n' "$BIND"; sleep 1 ) | envrun "$R" "$H" gateway 2> "$G.err" | true; echo "pipeline exit: ${PIPESTATUS[*]}"; echo "-- gateway log:"; cat "$G.err"

echo; echo "== D. the gateway ended by SIGKILL behind a reach; a new gateway asked again"
gw_start d; ask "$BIND"; HD=$(printf '%s' "$LAST" | jq -r .handle)
printf '%s\n' '{"reach":{"request_id":"h-1","handle":"'$HD'","sources":[{"source":"team","workspace":"ws-9"}]}}' >&9; kill -KILL "$GPID"; exec 9>&-; wait "$GPID" 2>/dev/null; echo "gateway exit: $?"; echo "output: $(sed -n '2,$p' "$G.out")"
gw_start d2; ask '{"reach":{"request_id":"h-1","handle":"'$HD'","sources":[{"source":"team","workspace":"ws-9"}]}}'; ask "$BIND"; HD2=$(printf '%s' "$LAST" | jq -r .handle); [ "$HD" = "$HD2" ] && echo "the handle is the first gateway's" || echo "the handle is a new one"
ask '{"reach":{"request_id":"h-1","handle":"'$HD2'","sources":[{"source":"team","workspace":"ws-9"}]}}'; gw_end
