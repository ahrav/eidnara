#!/usr/bin/env bash
# Seat h144: every pair that a Find answers reads `content` under that pair, over memories of several shapes: plain
# text, a capture's record as rationale, a text that holds a secret the build masks, text outside ASCII, a long
# text, and a corrected memory. Usage: ROOT=<fresh data root> BUILD=<payload dir> bash find-read-agree.sh
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"

raw() { # raw <name> <memory-json>
    seed "{\"workspace\":\"ws-a\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$1\",\"memory\":$2}}}"
}
mem() { jq -cn --arg c "$1" --arg s "$2" --arg r "$3" --arg k "${4:-assistant}" --arg l "${5:-eidnara_memory}" '{category:$c,summary:$s,rationale:$r,source_kind:$k,lineage:$l}'; }

raw plain "$(mem FACT 'the quay ferry leaves at noon' 'because the tide allows it')" > /dev/null
raw capture "$(mem FACT 'User stated: the quay gate closes at nine' "$(jq -cn '{source:"memory_capture",lead:"about the quay",quote:"the gate closes at nine",message_id:"m-1"}')" user)" > /dev/null
raw secret "$(mem FACT 'the quay deploy key is AKIAIOSFODNN7EXAMPLE and password=hunter2hunter2' 'aws_secret_access_key=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY for the quay')" > /dev/null
raw unicode "$(mem PATTERN 'quay: tabs — not spaces “quoted” 😀 é' 'the quay rule')" > /dev/null
raw long "$(mem FACT "quay $(head -c 60000 /dev/zero | tr '\0' 'z')" 'a long quay text')" > /dev/null
first=$(raw corrected "$(mem FACT 'the quay opens at six' '')")
correct ws-a "$(printf '%s' "$first" | jq -r .object_id)" "$(printf '%s' "$first" | jq -r .revision)" "the quay opens at seven" > /dev/null

gw_open ws-a || exit 1
found=$(gw_find quay 32)
count=$(printf '%s' "$found" | jq '.results | length')
printf 'the Find: %s results, %s\n' "$count" "$(printf '%s' "$found" | jq -c '.sources')"
bad=0
for i in $(seq 0 $((count - 1))); do
    key=$(printf '%s' "$found" | jq -r ".results[$i].key") rev=$(printf '%s' "$found" | jq -r ".results[$i].revision")
    answer=$(gw_read "$key" "$rev")
    outcome=$(printf '%s' "$answer" | jq -r .outcome)
    printf '%s at %s: %s, summary %.48s\n' "$key" "$rev" "$outcome" "$(printf '%s' "$answer" | jq -r '.content.summary // ""')"
    [ "$outcome" = content ] && [ "$(printf '%s' "$answer" | jq -r .revision)" = "$rev" ] || bad=$((bad + 1))
done
gw_close
host stop > /dev/null
[ "$count" -eq 6 ] || { echo "FAILED: the Find answered $count of 6 memories"; exit 1; }
[ "$bad" -eq 0 ] || { echo "FAILED: $bad pairs of the Find do not read content under their revision"; exit 1; }
echo "each of the $count pairs reads content under the revision the Find answered"
