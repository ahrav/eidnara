# crowd.sh: seat h463's cell "what copies of one rule cost a later session's search".
#   crowd.sh <arm: tip|proto>
# One project: four rules that hold the word zqcrowd<arm> each once, then a fifth rule of that word created five times
# (five tool-call ids, as a model that says its create again). A later session's eidnara_search for the word, limit 5.
# Prints the rows of the store, the ids and the first line of each result.
ARM=$1
source "$HOME/research/outside/rig/env.sh"
R=$S/r/crowd-$ARM; P=$S/p/crowd-$ARM; mkdir -p "$P"
up "$R" || exit 1
W=zqcrowd$ARM
mk() { echo '{"label":"'$1'","project":"'$P'","session":"ses-a","kind":"memory","toolCallId":"'$1'","action":"create","args":{"category":"PROJECT_RULES","content":"'"$2"'","reason":"the user asked the agent to remember it"}}'; }
steps="$(mk a1 "The $W suite runs on every push."),$(mk a2 "The $W suite needs Node 24."),$(mk a3 "The $W suite writes its report to the reports folder."),$(mk a4 "The $W suite is skipped on documentation changes.")"
for c in c1 c2 c3 c4 c5; do steps="$steps,$(mk $c "The $W suite must pass before a release.")"; done
tool "$R" opencode - "[$steps]" | grep -o '"outcome\\":\\"[a-z ]*' | sort | uniq -c | tr '\n' ' '; echo
echo "rows that hold the word (all|live): $(rows_with "$R" "$W")"
tool "$R" opencode - '[{"label":"search","project":"'$P'","session":"ses-later","kind":"search","query":"'$W' suite","limit":5}]' > "$S/crowd-$ARM.json"
jq -r '"delivered: \(.delivered)"' "$S/crowd-$ARM.json"
jq -r '.answer' "$S/crowd-$ARM.json" | grep -A1 -E '^\[[0-9]\]' | grep -v -E '^\[|^--' | sort | uniq -c | sort -rn
down "$R"; rm -rf "$R" "$R.out" "$R.err" "$P" "$S/crowd-$ARM.json"
