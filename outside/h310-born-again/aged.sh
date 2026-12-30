#!/bin/bash
# aged.sh <outdir>: a session id whose lineage ran out, used by another project. The Memory Store prunes a session's
# lineage row (`transform_session_roots`) at its open once the session was idle for 30 days, and keeps the session's
# other rows. No test here changes the host's clock: in a stopped copy of the base, the times of the first project's
# two sessions are set back by 31 days (`cache_state.last_activity_at`, whose trigger carries it to the lineage row,
# and `transform_session_roots.observed_at`), which is what 31 idle days leave in those columns. Then the daemon is
# started, and the neighbour's project, which never used that id, opens a Pi session under the id main1 with call ids
# that count from one (the steps of cross.sh). No delete is sent.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
out="$1"; mkdir -p "$out"; export H287_SLOW_MS=0
zeta="$SCR/w/zeta/app"; root=ag; db="$SCR/$root/eidnara/context/store.db"
cp "$SCR/ans/cross/steps.json" "$out/steps.json"
rm -rf "$SCR/$root"; cp -a "$SCR/snap/base" "$SCR/$root"
{
  echo "lineage rows before: $(sqlite3 "$db" "select group_concat(session_id || ' ' || project_root, '; ') from transform_session_roots where session_id in ('main1','late1')")"
  sqlite3 "$db" "update cache_state set last_activity_at = last_activity_at - 31*86400000 where session_id in ('main1','late1'); update transform_session_roots set observed_at = observed_at - 31*86400000 where session_id in ('main1','late1');"
  echo "set back by 31 days: $(sqlite3 "$db" "select count(*) from transform_session_roots where session_id in ('main1','late1') and max(observed_at, coalesce(session_activity_at, observed_at)) < (strftime('%s','now') - 30*86400) * 1000") of 2 lineage rows are older than 30 days"
  hstart "$root"; sleep 2
  echo "the daemon's log at this open: $(grep -a 'idle transform session roots' "$SCR/$root/.eidnara-coordination/eidnara.log" | tail -1 | cut -c1-200)"
  echo "the neighbour's session main1: $(pi_day "$root" "$zeta" "$out/pi" main1 "$out/steps.json")"
  jq -c '.[] | select(.tool != null) | {tool, text: (.args.content // .args.action), answer: (.result | tostring | if startswith("{") then (fromjson | "\(.outcome) \(.objectId // "")") else (split("\n") | .[0:3] | join(" / ")) end)}' "$out/pi/main1.out.json"
  echo "notices: $(jq -c '[.[-1].notices[] | .[0:200]]' "$out/pi/main1.out.json")"
  printf '%s\n' '{"find_read":{"query":"wexc wexd wexe"}}' > "$out/queries.jsonl"
  gw "$root" "$(jq -cn --arg d "$zeta" '{versions:[1,2],workspace:"zeta",principal:"pat",host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/queries.jsonl" > "$out/gw.out" 2>&1
  echo "served to the neighbour afterwards: memory tool records $(grep -o 'wexc0[1-5]' "$out/gw.out" | sort -u | wc -l) of 5, the typed rule $(grep -o 'wexd01' "$out/gw.out" | sort -u | wc -l) of 1"
  echo "markers of the first project in the neighbour's last request: $(grep -o 'kesh[a-h]0[1-5]' "$out/pi/main1.last-request.json" | sort -u | wc -l)"
  hstop "$root"
  cp "$db" "$out/.db"; for side in -wal -shm; do rm -f "$out/.db$side"; [ -f "$db$side" ] && cp "$db$side" "$out/.db$side"; done
  echo "notes of the neighbour's session main1 in the store: $(sqlite3 "$out/.db" "select count(*) from notes where session_id = 'main1' and content like '%wexe%'") of 2"
  echo "lineage rows of main1 afterwards: $(sqlite3 "$out/.db" "select group_concat(project_root, '; ') from transform_session_roots where session_id = 'main1'")"
  echo "rows of the first project's session that still stand under the id main1: cache_state $(sqlite3 "$out/.db" "select count(*) from cache_state where session_id = 'main1'"), notes $(sqlite3 "$out/.db" "select count(*) from notes where session_id = 'main1' and content like '%kesh%'"), command ledger $(sqlite3 "$out/.db" "select count(*) from facade_mutation_ledger where identity_scope = 'main1'")"
  rm -f "$out"/.db*
} > "$out/aged.txt" 2>&1
rm -rf "$SCR/$root"; cat "$out/aged.txt"
