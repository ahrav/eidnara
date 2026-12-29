#!/bin/bash
# stalled2-tip.sh: the first case of stalled2.sh alone, for a run on the tip's execute.ts.
. "$HOME/research/outside/lib.sh"
R=$S/r14; CF="$R/eidnara/run/connection.json"; P="$S/proj5"; DP=$(cat "$R.pid")
TOOLENV=(env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R")
tool() { "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$@"; }
say() { printf '%s\n' "$*"; }
W=${1:-stalledcreate3}
say "== memory tool create, cancelled 400 ms after it was sent to a stopped daemon"
( exec env -i H249_LINGER_MS=${LINGER:-0} H249_PAUSE_MS=700 PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" bun "$OUT/tool.ts" "$CF" "$P" st-4 memory "stall-$W" create '{"content":"The '$W' gate stays shut.","category":"PROJECT_RULES"}' 400 ) > "$S/stalled3.out" 2> "$S/stalled3.err" &
pid=$!; sleep 0.45; say "the driver said on standard error: [$(tr '\n' ' ' < "$S/stalled3.err")]"; kill -STOP "$DP"
while [ ! -s "$S/stalled3.out" ]; do sleep 0.05; done; say "the tool answered: $(cut -c1-330 "$S/stalled3.out")"
say "while the daemon is stopped: rows that hold the word $(rows_with "$R" "$W")"; sleep 1; kill -CONT "$DP"; sleep 1.5; say "the driver process still stands: $(kill -0 "$pid" 2>/dev/null && echo yes || echo no)"
say "1.5 s behind the daemon's SIGCONT: rows that hold the word $(rows_with "$R" "$W")"
say "-- the model asks again in a new turn (a new call id): $(tool st-4 memory "again-$W" create '{"content":"The '$W' gate stays shut.","category":"PROJECT_RULES"}' | cut -c1-210)"
say "rows that hold the word now: $(rows_with "$R" "$W")"
