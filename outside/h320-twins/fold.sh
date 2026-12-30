#!/bin/bash
# fold.sh <tag> [own|copy] [ba]: a folded history and a second user of its session id. This runs on the repository's
# direct-host fixture and not on the release build: the daemon's own library with a scripted model execution, over a
# store in which the first forty messages of the session `twin-1` stand folded into twenty segments (`eval_runner
# scale-seed`, as the repository's folding tests seed them).
#   A (principal ann) opens twin-1 with the transcript that the segments were made of (ids m1..m50, "message <n> body")
#   B (principal bob) opens twin-1 in the same directory, with a transcript of its own (ids d1..d50, "dovo <n> body"),
#     or with `copy` a copy of A's transcript, as where a session's file is handed over
# Both are open at once and type by turns (meetings/fold.sched; `ba` lets B type first).
# For each request (folds.tsv): whether its first message is Eidnara's history, how many segments it holds, and the
# numbers of A's and of B's messages that the request holds in the raw.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; kind="${2:-own}"; order="${3:-ab}"; sb="${4:-twin-1}"   # a fourth word gives B a session id of its own: the control
root="$SCR/fx-$tag"; rm -rf "$root"; mkdir -p "$root"
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$H320_REPO/target/debug/examples/direct_host_fixture" EIDNARA_E2E_EVAL_RUNNER_BIN="$H320_REPO/target/debug/examples/eval_runner"
(cd "$H320_REPO" && HOME="$H320_HOME" bun "$TOOLS/fixture.ts" "$root" twin-1 > "$root/fixture.log" 2>&1) &
fx=$!
waitfile "$root/connection.path" 180 || { echo "the fixture did not start"; tail -5 "$root/fixture.log"; exit 1; }
data="$(dirname "$(dirname "$(dirname "$(cat "$root/connection.path")")")")"
rel="fx-$tag/$(basename "$data")"   # the data root below the scratch directory; a link in the path is refused by the plugin
dir="$root/proj"; mkdir -p "$dir"
pre="$root/pre.sh"
{ echo '#!/bin/bash'; echo "cd '$H320_REPO'"
  echo "bun '$TOOLS/mksession.ts' \"\$1/a/sessions/twin-1.jsonl\" twin-1 '$dir' 50 m message"
  if [ "$kind" = copy ]; then echo "bun '$TOOLS/mksession.ts' \"\$1/b/sessions/$sb.jsonl\" $sb '$dir' 50 m message"
  else echo "bun '$TOOLS/mksession.ts' \"\$1/b/sessions/$sb.jsonl\" $sb '$dir' 50 d dovo"; fi; } > "$pre"; chmod +x "$pre"
sched="$TOOLS/meetings/fold.sched"
if [ "$order" = ba ]; then sched="$root/fold-ba.sched"; sed 's/^go a /go X /; s/^go b /go a /; s/^go X /go b /' "$TOOLS/meetings/fold.sched" > "$sched"; fi
H320_RA="$rel" H320_NO_START=1 H320_ASK=0 H320_PRE="$pre" H320_SUMMARIZER=fixture/deterministic H320_SA=twin-1 H320_SB="$sb" H320_DA="$dir" H320_DB="$dir" \
  "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/fold.a.json" "$TOOLS/meetings/fold.b.json" "$sched" > /dev/null 2>&1
out="$SCR/ans/$tag"
printf 'twin\tn\tkind\tlast user text\tfirst message is the history\tsegments\tA messages in the raw\tB messages in the raw\n' > "$out/folds.tsv"
for x in a b; do
  s=twin-1; [ "$x" = b ] && s="$sb"; f="$out/$x/$s.all-requests.json"; [ -f "$f" ] || continue
  n="$(jq 'length' "$f")"; i=0
  while [ "$i" -lt "$n" ]; do
    one="$(jq -c ".[$i]" "$f")"
    kindof=turn; case "$(jq -r '.systemPrompt // ""' <<< "$one")" in "Extract durable"*) kindof=extract;; esac
    last="$(jq -r '[.messages[]? | select(.role == "user")] | last | (if (.content | type) == "string" then .content else ([.content[]? | .text // ""] | join(" ")) end) // ""' <<< "$one" | tr '\n\t' '  ' | cut -c1-30)"
    first="$(jq -r '.messages[0] | (if (.content | type) == "string" then .content else ([.content[]? | .text // ""] | join(" ")) end) // ""' <<< "$one")"
    hist=no; grep -q '<session-history>' <<< "$first" && hist=yes
    segs="$(grep -oE '<segment[ >]|^## |messages? [0-9]+-[0-9]+' <<< "$first" | wc -l)"
    am="$(grep -oE 'message [0-9]+ body' <<< "$one" | sort -u | wc -l)"; bm="$(grep -oE 'dovo [0-9]+ body' <<< "$one" | sort -u | wc -l)"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$x" "$((i + 1))" "$kindof" "$last" "$hist" "$segs" "$am" "$bm" >> "$out/folds.tsv"
    i=$((i + 1))
  done
done
# what the store holds of the session afterwards, from a copy of its files while the fixture still runs
mkdir -p "$out/store"; cp "$data"/eidnara/context/store.db* "$out/store/" 2>/dev/null
{ echo "segments of twin-1 in the store afterwards: $(sqlite3 "$out/store/store.db" "select count(*) from history_segments where session_id = 'twin-1'" 2>&1)"
  echo "session rows: $(sqlite3 "$out/store/store.db" "select group_concat(session_id || ' v' || row_version || ' reader=' || coalesce(json_extract(meta, '$.project_memory_reader'), '-') || ' folded_seq=' || coalesce(json_extract(meta, '$.folded_history_segment_seq'), '-') || ' revert_epoch=' || coalesce(json_extract(meta, '$.revert_epoch'), '-'), '; ') from cache_state" 2>&1)"; } > "$out/store.txt"
rm -rf "$out/store"
touch "$root/stop"; wait "$fx" 2>/dev/null

cat "$out/order.log"; cat "$out/folds.tsv"; cat "$out/store.txt"
