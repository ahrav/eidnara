#!/usr/bin/env bash
# seat h515, the lead's second question of 06:59 UTC: census.sh behind `eidnara-host workspace delete-memory`, on a project that a
# gateway wrote and on one that a Pi session worked in. The tip's debug build (4f7f3d729b), a data root of its own (kdel).
export ROOT=kdel BUILD=tip
. /data/tsw/tmp/h515.PBlvGe/env.sh
settle() { local tip cp i; for i in $(seq 1 60); do read -r tip cp < <(sqlite3 -readonly "$(KDB)" "select (select max(commit_seq) from commit_log), (select min(checkpoint_commit_seq) from outbox_consumers);" | tr '|' ' '); [ "$tip" = "$cp" ] && break; sleep 0.5; done; echo "  settled: the log's tip $tip, the daemon's own consumer at $cp" | tee -a $W; }
GW="$S/pd/gwproj"; PI="$S/pd/piproj"; mkdir -p "$GW/.git" "$PI/.git"
note "Q2 the data root kdel (the tip's debug build): a project that a gateway wrote (\$S/pd/gwproj, ten memories by the seeding statement) and one that Pi worked in (\$S/pd/piproj, two Pi sessions, four memories by the memory tool)"
fresh
G=$(map ws-gw "$GW"); : > "$S/keys-gw.txt"
for i in 1 2 3 4 5 6 7 8 9 10; do sput "$G" "g$i" "gw rule $i: pier $i is swept at hour $i" | jq -r '[.object_id,.revision]|join(" ")' >> "$S/keys-gw.txt"; done
wc -l < "$S/keys-gw.txt"
pirun "Q2-PI1 a Pi session in the project writes three memories of the project and one of alice's own" "$PI" alice - 'eidnara_memory={"action":"create","content":"The piproj wharf bell rings at seven.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"The piproj wharf gate closes at dusk.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"The piproj wharf crane is oiled on fridays.","category":"PROJECT_RULES","forProject":true}' 'eidnara_memory={"action":"create","content":"Alice prefers the piproj wharf log in metric units.","category":"PROJECT_RULES"}' | cut -c1-200
jq -r 'select(.input.action=="create") | .result | fromjson | .objectId' "$S/pi.last" | jq -R . | jq -c -s . > "$S/q2-pi-ids.json"; cat "$S/q2-pi-ids.json"
pirun "Q2-PI2 a second Pi session in the project reads the four by id and searches them" "$PI" alice - "eidnara_memory={\"action\":\"get\",\"objectIds\":$(cat "$S/q2-pi-ids.json")}" 'eidnara_search={"query":"piproj wharf","sources":["memory"],"limit":20}' | cut -c1-420
settle
note "Q2 BEFORE the delete: a mapped Bind at the gateway's project, the operator's read of both, and the census of both"
answers q2-gw-before "$(bm ws-gw "$GW")" "$S/keys-gw.txt"
run host workspace show --workspace ws-gw --directory "$GW"
run host workspace show --workspace any --directory "$PI"
"$S/census.sh" "$GW" gwproj 2>&1 | tee -a $W | cut -c1-200
"$S/census.sh" "$PI" piproj 2>&1 | tee -a $W | cut -c1-200
"$S/rowcount.sh" q2-before > /dev/null
note "Q2 THE DELETE of each, as the usage gives it"
for try in 1 2 3; do run host workspace delete-memory --workspace ws-gw --directory "$GW" --operator op1 > "$S/q2-del-gw.out"; cat "$S/q2-del-gw.out"; grep -q '"state":"done"' "$S/q2-del-gw.out" && break; sleep 2; done
for try in 1 2 3; do run host workspace delete-memory --workspace any --directory "$PI" --operator op1 > "$S/q2-del-pi.out"; cat "$S/q2-del-pi.out"; grep -q '"state":"done"' "$S/q2-del-pi.out" && break; sleep 2; done
settle
note "Q2 BEHIND the delete: the same Bind, the operator's read, a new Pi session, and the census of both"
answers q2-gw-after "$(bm ws-gw "$GW")" "$S/keys-gw.txt"
run host workspace show --workspace ws-gw --directory "$GW"
run host workspace show --workspace any --directory "$PI"
pirun "Q2-PI3 a new Pi session in the project behind the delete reads the four by id and searches them" "$PI" alice - "eidnara_memory={\"action\":\"get\",\"objectIds\":$(cat "$S/q2-pi-ids.json")}" 'eidnara_search={"query":"piproj wharf","sources":["memory"],"limit":20}' | cut -c1-420
settle
"$S/census.sh" "$GW" gwproj 2>&1 | tee -a $W | cut -c1-200
"$S/census.sh" "$PI" piproj 2>&1 | tee -a $W | cut -c1-200
"$S/rowcount.sh" q2-after > /dev/null
echo "  rows of every table, before against behind the two deletes (and the third Pi session):" | tee -a $W
diff "$S/rows-q2-before.txt" "$S/rows-q2-after.txt" | grep '^[<>]' | tee -a $W
