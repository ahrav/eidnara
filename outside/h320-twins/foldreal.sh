#!/bin/bash
# foldreal.sh <tag> [own|copy] [ab|ba] [B's session id]: fold.sh's meeting on the release build (H320_MEETING names another). The store is seeded
# by `eval_runner scale-seed` (twenty segments over the first forty messages of `twin-1`) and then opened by the
# staged `eidnara-host`, which serves the stored segments and makes none of its own here.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; kind="${2:-own}"; order="${3:-ab}"; sb="${4:-twin-1}"
rm -rf "$SCR/$tag"; mkdir -m 700 "$SCR/$tag"
"$H320_REPO/target/debug/examples/eval_runner" scale-seed --state-root "$SCR/$tag" --session twin-1 --segments 20 > "$SCR/$tag.seed.log" 2>&1 || { echo "the seeding failed"; tail -3 "$SCR/$tag.seed.log"; exit 1; }
hstart "$tag"; sleep 1
dir="$SCR/w/acme/app"
pre="$SCR/$tag.pre.sh"
{ echo '#!/bin/bash'; echo "cd '$H320_REPO'"
  echo "bun '$TOOLS/mksession.ts' \"\$1/a/sessions/twin-1.jsonl\" twin-1 '$dir' 50 m message"
  if [ "$kind" = copy ]; then echo "bun '$TOOLS/mksession.ts' \"\$1/b/sessions/$sb.jsonl\" $sb '$dir' 50 m message"
  else echo "bun '$TOOLS/mksession.ts' \"\$1/b/sessions/$sb.jsonl\" $sb '$dir' 50 d dovo"; fi; } > "$pre"; chmod +x "$pre"
meeting="${H320_MEETING:-fold}"; sched="$TOOLS/meetings/$meeting.sched"
if [ "$order" = ba ]; then sched="$SCR/$tag.fold-ba.sched"; sed 's/^go a /go X /; s/^go b /go a /; s/^go X /go b /' "$TOOLS/meetings/$meeting.sched" > "$sched"; fi
H320_KEEP=1 H320_ASK=0 H320_PRE="$pre" H320_SA=twin-1 H320_SB="$sb" "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/$meeting.a.json" "$TOOLS/meetings/$meeting.b.json" "$sched" > /dev/null 2>&1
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
    segs="$(grep -cE '^## [0-9]+-[0-9]+ ' <<< "$first")"
    am="$(grep -oE 'message [0-9]+ body' <<< "$one" | sort -u | wc -l)"; bm="$(grep -oE 'dovo [0-9]+ body' <<< "$one" | sort -u | wc -l)"
    [ "$kindof" = turn ] && printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$x" "$((i + 1))" "$kindof" "$last" "$hist" "$segs" "$am" "$bm" >> "$out/folds.tsv"
    i=$((i + 1))
  done
done
{ echo "segments of twin-1 in the store afterwards: $(sqlite3 "file:$SCR/$tag/eidnara/context/store.db?mode=ro" "select count(*) from history_segments where session_id = 'twin-1'" 2>&1)"
  echo "notices: A $(jq -c '.[-1].notices | map(.[0:60])' "$out/a/twin-1.out.json" 2>/dev/null) B $(jq -c '.[-1].notices | map(.[0:60])' "$out/b/$sb.out.json" 2>/dev/null)"; } > "$out/store.txt"
[ "${H320_KEEPROOT:-0}" = 1 ] || rm -rf "$SCR/$tag"; rm -f "$SCR/$tag.seed.log" "$pre"   # H320_KEEPROOT=1 keeps the data root, as to read the daemon's log
cat "$out/folds.tsv"; cat "$out/store.txt"
