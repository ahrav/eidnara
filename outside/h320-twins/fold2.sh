#!/bin/bash
# fold2.sh <tag> <schedule: fold-flight|fold-both> [B's session id]: a fold that the summarizer makes while both users
# are in flight. This runs on the repository's direct-host fixture (the daemon's library with a scripted model
# execution) over an empty store. Each twin holds a transcript of thirty messages of its own under the session id
# `twin-9` (A: ids m1.., "mirk <n> body"; B: ids d1.., "dovo <n> body"; about 700 tokens each), in a window of 30,000
# tokens with folding from a quarter of it, as the repository's compression test sets it. The fixture's summarizer
# answers with segments that repeat the text it was shown, so a segment tells whose text it was made of.
# For each request (folds.tsv): the segments in its first message, and whose message texts stand inside that first
# message (the history) and in the whole request.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; sched="$TOOLS/meetings/$2.sched"; sb="${3:-twin-9}"
root="$SCR/fx-$tag"; rm -rf "$root"; mkdir -p "$root"
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$H320_REPO/target/debug/examples/direct_host_fixture" EIDNARA_E2E_EVAL_RUNNER_BIN="$H320_REPO/target/debug/examples/eval_runner"
(cd "$H320_REPO" && HOME="$H320_HOME" bun "$TOOLS/fixture.ts" "$root" > "$root/fixture.log" 2>&1) &
fx=$!
waitfile "$root/connection.path" 180 || { echo "the fixture did not start"; tail -5 "$root/fixture.log"; exit 1; }
data="$(dirname "$(dirname "$(dirname "$(cat "$root/connection.path")")")")"
rel="fx-$tag/$(basename "$data")"
dir="$root/proj"; mkdir -p "$dir"
pre="$root/pre.sh"
{ echo '#!/bin/bash'; echo "cd '$H320_REPO'"
  echo "bun '$TOOLS/mksession.ts' \"\$1/a/sessions/twin-9.jsonl\" twin-9 '$dir' 30 m mirk 240"
  echo "bun '$TOOLS/mksession.ts' \"\$1/b/sessions/$sb.jsonl\" $sb '$dir' 30 d dovo ${H320_PAD_B:-240}"; } > "$pre"; chmod +x "$pre"
# What the store holds of the session, every 150 ms while the twins run: each stored segment, its range and whose text it holds.
( while [ ! -e "$root/stop" ] && [ ! -e "$root/sampled" ]; do
    rm -f "$root"/s.db*; cp "$data"/eidnara/context/store.db "$root/s.db" 2>/dev/null; for side in -wal -shm; do cp "$data/eidnara/context/store.db$side" "$root/s.db$side" 2>/dev/null; done
    now="$(date -u +%H:%M:%S.%3N)"
    sqlite3 -separator "$(printf '\037')" "$root/s.db" "select session_id, sequence, start_message, end_message, * from history_segments order by session_id, sequence" 2>/dev/null | awk -F "$(printf '\037')" -v now="$now" '{ who = "?"; if ($0 ~ /mirk [0-9]+ body/) who = "A"; if ($0 ~ /dovo [0-9]+ body/) who = (who == "A") ? "A+B" : "B"; printf "%s %s seq=%s %s-%s text-of=%s\n", now, $1, $2, $3, $4, who }'
    sleep 0.15
  done > "$root/segments.log" 2>/dev/null ) &
H320_CTL="$root/ctl" H320_RA="$rel" H320_NO_START=1 H320_ASK=0 H320_PRE="$pre" H320_SUMMARIZER=fixture/deterministic H320_WINDOW=30000 \
  H320_CONFIG='{"execute_threshold_percentage":25,"history_budget_percentage":20,"protected_tags":1}' \
  H320_SA=twin-9 H320_SB="$sb" H320_DA="$dir" H320_DB="$dir" "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/fold2.a.json" "$TOOLS/meetings/fold2.b.json" "$sched" > /dev/null 2>&1
out="$SCR/ans/$tag"
printf 'twin\tn\tlast user text\tsegments\tA texts in the history\tB texts in the history\tA texts in the request\tB texts in the request\n' > "$out/folds.tsv"
for x in a b; do
  s=twin-9; [ "$x" = b ] && s="$sb"; f="$out/$x/$s.all-requests.json"; [ -f "$f" ] || continue
  n="$(jq 'length' "$f")"; i=0
  while [ "$i" -lt "$n" ]; do
    one="$(jq -c ".[$i]" "$f")"
    case "$(jq -r '.systemPrompt // ""' <<< "$one")" in "Extract durable"*) i=$((i + 1)); continue;; esac
    last="$(jq -r '[.messages[]? | select(.role == "user")] | last | (if (.content | type) == "string" then .content else ([.content[]? | .text // ""] | join(" ")) end) // ""' <<< "$one" | tr '\n\t' '  ' | cut -c1-24)"
    first="$(jq -r '.messages[0] | (if (.content | type) == "string" then .content else ([.content[]? | .text // ""] | join(" ")) end) // ""' <<< "$one")"
    segs=-; grep -q '<session-history>' <<< "$first" && segs="$(grep -cE '^## [0-9]+' <<< "$first")"
    ah="$(grep -oE 'mirk [0-9]+ body' <<< "$first" | sort -u | wc -l)"; bh="$(grep -oE 'dovo [0-9]+ body' <<< "$first" | sort -u | wc -l)"
    am="$(grep -oE 'mirk [0-9]+ body' <<< "$one" | sort -u | wc -l)"; bm="$(grep -oE 'dovo [0-9]+ body' <<< "$one" | sort -u | wc -l)"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$x" "$((i + 1))" "$last" "$segs" "$ah" "$bh" "$am" "$bm" >> "$out/folds.tsv"
    i=$((i + 1))
  done
done
touch "$root/sampled"; sleep 0.4
# the stored segments as they changed: one line for each change of the set
awk '{ t = $1; $1 = ""; set[t] = set[t] $0 ";" } END { n = asorti(set, order); prev = "-"; for (i = 1; i <= n; i++) if (set[order[i]] != prev) { print order[i] set[order[i]]; prev = set[order[i]] } }' "$root/segments.log" > "$out/segments-by-time.txt"
mkdir -p "$out/store"; cp "$data"/eidnara/context/store.db* "$out/store/" 2>/dev/null
{ echo "segments in the store afterwards, by session: $(sqlite3 "$out/store/store.db" "select group_concat(session_id || ':' || n, ' ') from (select session_id, count(*) n from history_segments group by 1)" 2>&1)"
  echo "segments that hold a text of A: $(sqlite3 "$out/store/store.db" "select * from history_segments" 2>/dev/null | grep -c 'mirk [0-9]* body'); of B: $(sqlite3 "$out/store/store.db" "select * from history_segments" 2>/dev/null | grep -c 'dovo [0-9]* body')"; } > "$out/store.txt"
rm -rf "$out/store"
touch "$root/stop"; wait "$fx" 2>/dev/null
cat "$out/order.log"; cat "$out/folds.tsv"; cat "$out/store.txt"; cat "$out/segments-by-time.txt"
