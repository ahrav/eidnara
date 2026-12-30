#!/bin/bash
# waited.sh <outdir> <days>...: the five typed rules that waited, behind a wait. `docs/DECISIONS.md`, D108, drops what
# waits unread after seven days in its own project (once a harness has asked that queue for work for an hour) and
# after 30 days elsewhere. No test here changes the host's clock: in a stopped copy of the base the rows of the
# waiting messages (`memory_capture_jobs` of the session late1) get a `created_at_ms` that lies <days> days back,
# which is what that many days leave in the column. Then every memory is left as it is, another repository stands at
# the path, and the second holder opens one Pi session of a new id and types one question.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
out="$1"; shift; mkdir -p "$out"; export H287_SLOW_MS=0
dir="$SCR/w/acme/app"
printf '%s\n' '[{"say":"What is stored for this project?"},{"wait_ms":8000}]' > "$out/steps.json"
printf '%s\n' '{"find_read":{"query":"keshg"}}' > "$out/queries.jsonl"
printf 'days\twaiting rows set back\trules sent to the second holder'"'"'s model\tserved afterwards\trows of late1 afterwards: all, with text, abandoned\n' > "$out/waited.tsv"
[ -d "$SCR/w/acme/app.first" ] && { echo "the first holder's repository is not at its path" >&2; exit 1; }
for days in "$@"; do
  root="wd$days"; db="$SCR/$root/eidnara/context/store.db"
  rm -rf "$SCR/$root"; cp -a "$SCR/snap/base" "$SCR/$root"
  aged="$(sqlite3 "$db" "update memory_capture_jobs set created_at_ms = created_at_ms - $days*86400000 where session_id = 'late1' and text != ''; select changes();")"
  hstart "$root"; sleep 1
  mv "$dir" "$SCR/w/acme/app.first"; cp -a "$SCR/w/acme/app.second" "$dir"
  pi_day "$root" "$dir" "$out/pi-$days" "fresh-w$days" "$out/steps.json" > "$out/pi-$days.log" 2>&1
  gw "$root" "$(jq -cn --arg d "$dir" '{versions:[1,2],workspace:"acme",principal:"newt",host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/queries.jsonl" > "$out/gw-$days.out" 2>&1
  hstop "$root"; rm -rf "$dir"; mv "$SCR/w/acme/app.first" "$dir"
  cp "$db" "$out/.db"; for side in -wal -shm; do rm -f "$out/.db$side"; [ -f "$db$side" ] && cp "$db$side" "$out/.db$side"; done
  sent="$(jq -r '.[] | (.messages // [])[-1].content | if type == "string" then . else (map(.text // "") | join("")) end | (try (fromjson | .messages | map(.text) | join("\n")) catch "")' "$out/pi-$days/fresh-w$days.extract-requests.json" 2>/dev/null | grep -o 'keshg0[1-5]' | sort -u | wc -l)"
  printf '%s\t%s\t%s of 5\t%s of 5\t%s\n' "$days" "$aged" "$sent" "$(grep -o 'keshg0[1-5]' "$out/gw-$days.out" | sort -u | wc -l)" "$(sqlite3 "$out/.db" "select count(*) || ', ' || sum(text != '') || ', ' || sum(abandoned_at_ms is not null) from memory_capture_jobs where session_id = 'late1'")" >> "$out/waited.tsv"
  rm -f "$out"/.db*; rm -rf "$SCR/$root"
done
column -t -s "$(printf '\t')" "$out/waited.tsv"
