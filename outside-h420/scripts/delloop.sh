#!/bin/bash
# delloop.sh: runs `workspace delete-memory` for one workspace until it prints done, one JSON line a run.
# usage: delloop.sh <root> <workspace> <out-file> [<max-runs>]
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; WS="$2"; OUT="$3"; MAX="${4:-80}"
cd "$S" || exit 1
run=1
while :; do
  s=$(date +%s%3N)
  out=$("${HOSTSH:-./host.sh}" "$ROOT" workspace delete-memory --workspace "$WS" --operator op1 2>"$OUT.err"); c=$?
  e=$(date +%s%3N)
  jq -cn --argjson run "$run" --argjson start "$s" --argjson end "$e" --argjson exit "$c" --arg out "$out" --arg err "$(head -c 300 "$OUT.err")" \
    '{run:$run,start:$start,end:$end,ms:($end-$start),exit:$exit,out:$out,err:$err}' >> "$OUT"
  [ "$c" = 0 ] && break
  run=$((run+1)); [ "$run" -gt "$MAX" ] && break
done
