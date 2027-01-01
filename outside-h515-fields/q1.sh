#!/usr/bin/env bash
# seat h515, the lead's first question of 06:59 UTC: the row T7 once more on the branch of ticket #2669
# (eid/eid-1/2669-import-under-another-id at fa8c42963b): the debug build of that commit (BUILD=t2669), a data root of its own (k2669),
# the checkout standing at that commit for the Pi plugin and its harness.
export ROOT=k2669 BUILD=t2669
. /data/tsw/tmp/h515.PBlvGe/env.sh
A="$S/p2669/alpha"; AR="$S/p2669/alpha-renamed"; mkdir -p "$A/.git"
note "Q1 the data root k2669, the build of fa8c42963b (sha256 $(sha256sum < $prog | cut -c1-64)): the project alpha at \$S/p2669/alpha, ten memories by the seeding statement under a mapped statement"
fresh
M=$(map ws-alpha "$A"); : > "$S/keys-q1.txt"
for i in 1 2 3 4 5 6 7 8 9 10; do sput "$M" "a$i" "alpha rule $i: berth $i takes ships of forty metres" | jq -r '[.object_id,.revision]|join(" ")' >> "$S/keys-q1.txt"; done
cat "$S/keys-q1.txt" | tr '\n' ';'; echo
note "Q1-T0 nothing moved: a mapped Bind at alpha, a Find of rule and a Read of each of the ten kept pairs"
answers q1-t0 "$(bm ws-alpha "$A")" "$S/keys-q1.txt"
note "Q1-T7 the folder renamed (mv \$S/p2669/alpha \$S/p2669/alpha-renamed), an empty folder at the old path (mkdir -p \$S/p2669/alpha), archive, export, import at the new path"
mv "$A" "$AR"; mkdir -p "$A"
run host workspace show --workspace ws-alpha --directory "$A"
run host workspace archive --workspace ws-alpha --directory "$A" --operator op1
run host workspace export --workspace ws-alpha --directory "$A" --operator op1 --to "$S/alpha-2669.export"
echo "  the file: $(wc -l < "$S/alpha-2669.export") lines, $(wc -c < "$S/alpha-2669.export") bytes; its first line: $(head -1 "$S/alpha-2669.export")" | tee -a $W
run host workspace import --workspace ws-alpha --directory "$AR" --operator op1 --from "$S/alpha-2669.export"
run host workspace show --workspace ws-alpha --directory "$AR"
note "Q1-B a mapped Bind at the new path (version 2, alice): a Find of rule, and a Read of each of the ten pairs that were kept before the rename"
answers q1-new-oldkeys "$(bm ws-alpha "$AR")" "$S/keys-q1.txt"
echo "  the Find's results, one a line (key, revision, label, provenance):" | tee -a $W
sed -n 2p "$S/ans-q1-new-oldkeys.txt" | jq -r '.results[] | "    \(.key) \(.revision) label=\(.label) provenance=\(.provenance|tojson)"' | tee -a $W
sed -n 2p "$S/ans-q1-new-oldkeys.txt" | jq -r '.results[] | "\(.key) \(.revision)"' > "$S/keys-q1-found.txt"
note "Q1-C the same Bind: a Read of each pair that the Find gave"
answers q1-new-newkeys "$(bm ws-alpha "$AR")" "$S/keys-q1-found.txt"
echo "  the Reads, one a line (request, outcome, text, provenance):" | tee -a $W
sed -n '3,$p' "$S/ans-q1-new-newkeys.txt" | jq -r '"    \(.request_id) \(.outcome) \(.content.summary // "") \(.provenance|tojson)"' | tee -a $W
note "Q1-D the rule of the ticket worked by hand: mem_ and the first 32 digits of the SHA-256 of the tag eidnara.import.key.v1, then the receiving term and the old id, each behind its length as eight big-endian bytes"
here="project:$(printf %s "$AR" | sha256sum | cut -c1-64)"; echo "  the receiving term: $here (${#here} bytes)" | tee -a $W
byhand=0; while read -r old rev; do
  [ ${#here} = 72 ] && [ ${#old} = 36 ] || { echo "  a length that the fixed bytes below do not fit"; break; }
  new="mem_$( { printf 'eidnara.import.key.v1'; printf '\0\0\0\0\0\0\0\x48%s' "$here"; printf '\0\0\0\0\0\0\0\x24%s' "$old"; } | sha256sum | cut -c1-32)"
  if grep -q "^$new $rev\$" "$S/keys-q1-found.txt"; then hit=found; byhand=$((byhand+1)); else hit="NOT among the Find's results"; fi
  echo "    $old -> $new: $hit" | tee -a $W
done < "$S/keys-q1.txt"; echo "  $byhand of 10 keys that the rule gives by hand stand among the Find's results" | tee -a $W
note "Q1-E the import sent again, and the old path's project"
run host workspace import --workspace ws-alpha --directory "$AR" --operator op1 --from "$S/alpha-2669.export"
run host workspace show --workspace ws-alpha --directory "$AR"
run host workspace show --workspace ws-alpha --directory "$A"
OLD=$(cut -d' ' -f1 "$S/keys-q1.txt" | jq -R . | jq -c -s .); NEW=$(cut -d' ' -f1 "$S/keys-q1-found.txt" | jq -R . | jq -c -s .)
pirun "Q1-PI a real Pi session in the renamed folder (principal alice): get by the ten old ids, get by the ids that the Find gave, and a search" "$AR" alice - "eidnara_memory={\"action\":\"get\",\"objectIds\":$OLD}" "eidnara_memory={\"action\":\"get\",\"objectIds\":$NEW}" 'eidnara_search={"query":"alpha rule berth","sources":["memory"],"limit":20}' | cut -c1-600
echo "  Pi's three answers, counted:" | tee -a $W
jq -r 'select(.tool=="eidnara_memory") | .result | fromjson | "    get: \(.memories|length) memories, \(.missingObjectIds|length) missing; labeled: \([.memories[].labeled]|group_by(.)|map("\(.[0]) x\(length)")|join(","))"' "$S/pi.last" | tee -a $W
jq -r 'select(.tool=="eidnara_search") | .result' "$S/pi.last" > "$S/q1-pi-search.txt"; echo "    search: $(grep -o 'mem_[0-9a-f]\{32\}' "$S/q1-pi-search.txt" | sort -u | wc -l) distinct memory ids in its text, of which $(grep -o 'mem_[0-9a-f]\{32\}' "$S/q1-pi-search.txt" | sort -u | grep -c -F -f <(cut -d' ' -f1 "$S/keys-q1-found.txt")) are ids that the Find gave and $(grep -o 'mem_[0-9a-f]\{32\}' "$S/q1-pi-search.txt" | sort -u | grep -c -F -f <(cut -d' ' -f1 "$S/keys-q1.txt")) are old ids" | tee -a $W
