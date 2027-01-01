#!/usr/bin/env bash
# seat h515, the lead's second question, the Pi project once more with the census taken straight behind the delete, ahead of any further session
# (q2.sh ran its third Pi session between the delete and the census). The same data root (kdel) and build (the tip's debug build).
export ROOT=kdel BUILD=tip
. /data/tsw/tmp/h515.PBlvGe/env.sh
settle() { local tip cp i; for i in $(seq 1 60); do read -r tip cp < <(sqlite3 -readonly "$(KDB)" "select (select max(commit_seq) from commit_log), (select min(checkpoint_commit_seq) from outbox_consumers);" | tr '|' ' '); [ "$tip" = "$cp" ] && break; sleep 0.5; done; echo "  settled: the log's tip $tip, the daemon's own consumer at $cp" | tee -a $W; }
words() { ( cd "$XDG_DATA_HOME" && echo "  files under the data root that hold the words 'piwork quay' as plain bytes: $(grep -r -a -l -F -- 'piwork quay' . 2>/dev/null | grep -v 'lifecycle/generations' | tr '\n' ' ')" ) | tee -a $W; }
PI="$S/pd/piwork"; mkdir -p "$PI/.git"
note "Q2b a second project that Pi works in (\$S/pd/piwork) on the data root kdel: two Pi sessions, four memories by the memory tool"
pirun "Q2b-PI1 a Pi session in the project writes three memories of the project and one of alice's own" "$PI" alice - 'eidnara_memory={"action":"create","content":"The piwork quay bell rings at seven.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"The piwork quay gate closes at dusk.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"The piwork quay crane is oiled on fridays.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"Alice prefers the piwork quay log in metric units.","category":"PROJECT_RULES"}' | cut -c1-160
jq -r 'select(.input.action=="create") | .result | fromjson | .objectId' "$S/pi.last" | jq -R . | jq -c -s . > "$S/q2b-pi-ids.json"
pirun "Q2b-PI2 a second Pi session in the project reads the four by id and searches them" "$PI" alice - "eidnara_memory={\"action\":\"get\",\"objectIds\":$(cat "$S/q2b-pi-ids.json")}" 'eidnara_search={"query":"piwork quay","sources":["memory"],"limit":20}' | cut -c1-300
settle
note "Q2b BEFORE the delete: the operator's read, the census, the words"
run host workspace show --workspace any --directory "$PI"
"$S/census.sh" "$PI" piwork 2>&1 | tee -a $W | cut -c1-200; words
note "Q2b THE DELETE, and straight behind it: the operator's read, the census, the words"
run host workspace delete-memory --workspace any --directory "$PI" --operator op1
settle
run host workspace show --workspace any --directory "$PI"
"$S/census.sh" "$PI" piwork 2>&1 | tee -a $W | cut -c1-200; words
pirun "Q2b-PI3 a new Pi session in the project behind the delete reads the four by id and searches them" "$PI" alice - "eidnara_memory={\"action\":\"get\",\"objectIds\":$(cat "$S/q2b-pi-ids.json")}" 'eidnara_search={"query":"piwork quay","sources":["memory"],"limit":20}' | cut -c1-300
settle
note "Q2b behind that third session: the census once more"
"$S/census.sh" "$PI" piwork 2>&1 | tee -a $W | cut -c1-200; words
