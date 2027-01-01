#!/usr/bin/env bash
# Walk 6: the ways a model would try first to keep a sentence for one person, and what each house of the own shelf answers.
set -uo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
try() { # tag who arguments
  local tag=$1 who=$2 args=$3
  "$S/t" "$who" '[1,2]' memory_write "$args" > "$R/f-$tag.json"
  echo "$tag: $(jq -c '.result.structuredContent' "$R/f-$tag.json") | isError=$(jq -c '.result.isError // false' "$R/f-$tag.json") | $(jq -r '.result.content[1].text' "$R/f-$tag.json")"
}
c='{"category":"PREFERENCE","summary":"I want British spelling in prose.","rationale":"vexamel q"}'
try own-top mirel "$(jq -cn --argjson c "$c" '{source:"memory",write_id:"h538-try-1",own:true,put:{content:$c}}')"
try own-in-put mirel "$(jq -cn --argjson c "$c" '{source:"memory",write_id:"h538-try-2",put:{own:true,content:$c}}')"
try scope-in-put mirel "$(jq -cn --argjson c "$c" '{source:"memory",write_id:"h538-try-3",put:{scope:"principal",content:$c}}')"
try applies-to-in-put mirel "$(jq -cn --argjson c "$c" '{source:"memory",write_id:"h538-try-4",put:{applies_to:"mirel",content:$c}}')"
try for-project-false mirel "$(jq -cn --argjson c "$c" '{source:"memory",write_id:"h538-try-5",forProject:false,put:{content:$c}}')"
try applies-to-in-content mirel "$(jq -cn '{source:"memory",write_id:"h538-try-6",put:{content:{category:"PREFERENCE",summary:"I want British spelling in prose.",rationale:"vexamel q",applies_to:"mirel"}}}')"
echo "-- the own shelf through memory_write"
k() { jq -r '.object_id' "$R/d-seed-$1.out"; }
try correct-own-o1-by-mirel mirel "$(jq -cn --arg k "$(k o1)" '{source:"memory",write_id:"h538-own-1",correct:{key:$k,revision:1,content:{category:"PREFERENCE",summary:"I want every answer in short sentences, also in reviews.",rationale:"vexamel o1"}}}')"
"$S/t" mirel '[1,2]' memory_read "$(jq -cn --arg k "$(k o1)" '{source:"memory",key:$k,revision:2}')" > "$R/f-read-o1-by-mirel.json"
echo "mirel reads o1 at 2: $(jq -c '.result.structuredContent | {outcome, s:.content.summary, provenance}' "$R/f-read-o1-by-mirel.json")"
try correct-own-o3-capture-by-mirel mirel "$(jq -cn --arg k "$(k o3)" '{source:"memory",write_id:"h538-own-2",correct:{key:$k,revision:1,content:{category:"PREFERENCE",summary:"User stated: Run the tests before you show me a diff, always.",rationale:"vexamel o3"}}}')"
try retire-own-o2-by-mirel mirel "$(jq -cn --arg k "$(k o2)" '{source:"memory",write_id:"h538-own-3",retire:{key:$k,revision:1}}')"
"$S/t" tomas '[1,2]' memory_read "$(jq -cn --arg k "$(k o4)" '{source:"memory",key:$k,revision:1}')" > "$R/f-read-o4-by-tomas.json"
echo "tomas reads mirel's o4: $(jq -c '.result.structuredContent' "$R/f-read-o4-by-tomas.json") | $(jq -r '.result.content[1].text' "$R/f-read-o4-by-tomas.json")"
try correct-o4-by-tomas tomas "$(jq -cn --arg k "$(k o4)" '{source:"memory",write_id:"h538-own-4",correct:{key:$k,revision:1,content:{category:"PREFERENCE",summary:"x",rationale:"vexamel o4"}}}')"
try retire-o4-by-tomas tomas "$(jq -cn --arg k "$(k o4)" '{source:"memory",write_id:"h538-own-5",retire:{key:$k,revision:1}}')"
echo "-- the workspace's shelf, changed from a named launch"
try correct-w2-by-mirel mirel "$(jq -cn --arg k "$(k w2)" '{source:"memory",write_id:"h538-ws-1",correct:{key:$k,revision:1,content:{category:"PREFERENCE",summary:"The project default branch is trunk, as I like it.",rationale:"vexamel w2"}}}')"
"$S/t" tomas '[1,2]' memory_read "$(jq -cn --arg k "$(k w2)" '{source:"memory",key:$k,revision:2}')" > "$R/f-read-w2-by-tomas.json"
echo "tomas reads w2 at 2: $(jq -c '.result.structuredContent | {outcome, s:.content.summary, provenance}' "$R/f-read-w2-by-tomas.json")"
echo "-- the other person's name in a launch"
"$S/t" mirel '[1,2]' memory_find '{"query":"vexamel","sources":["memory"],"limit":32}' > "$R/f-find-as-mirel-by-tomas.json"
echo "a launch that writes mirel finds: $(jq -c '.result.structuredContent | {n:(.results|length), own:([.results[]|select(.provenance.scope=="principal")]|length)}' "$R/f-find-as-mirel-by-tomas.json")"
