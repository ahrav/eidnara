#!/bin/bash
# Seat h302: one line a pair of joint P: for Pi and for OpenCode what the scripted session saw.
S=/data/tsw/tmp/h302.eBtHty
for pair in "$@"; do
  pi=$(jq -r '[ (if .create_error then "CREATE-ERROR" else "" end), "tools=\(.turn1.request.eidnara_tools // [] | length)", "m0=\(.turn1.request.m0_session_history // "-")", "create=\(if (.memory_create // "") | test("\"outcome\":\"applied\"") then "applied" elif .memory_create then "said:" + (.memory_create[0:60]) else "err" end)", "search=\(.search_has_memory_text // "-")", "s2search=\(.search2_has_memory_text // "-")/\(.search2_has_seeded_text // "-")", "notice=\([.notices_session1[]? | select(test("\"method\":\"notify\""))] | length)" ] | join(" ")' "$S/out/P/$pair-pi.json" 2>/dev/null || echo "NO-PI-RESULT")
  oc=$(jq -r '[ (if .create_error then "CREATE-ERROR" else "" end), "tools=\(.turn1.request.eidnara_tools // [] | length)", "m0=\(.turn1.request.m0_session_history // "-")", "block=\(.turn1.request.block_in_messages // "-")", "create=\(if (.memory_create // "") | test("\"outcome\":\"applied\"") then "applied" elif .memory_create then "said:" + (.memory_create[0:60]) else "err" end)", "search=\(.search_has_memory_text // "-")", "s2search=\(.search2_has_memory_text // "-")", "passes=\(.passes.served_from_transform // "-")/\(.passes.count // "-")" ] | join(" ")' "$S/out/P/$pair-oc.json" 2>/dev/null || echo "NO-OC-RESULT")
  echo "$pair | PI $pi | OC $oc"
done
