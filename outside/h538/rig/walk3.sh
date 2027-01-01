#!/usr/bin/env bash
# Walk 3: the other person corrects one sentence and retires another; what the first person then reads.
set -euo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
key() { jq -r '.result.structuredContent.key' "$R/a-put-p$1.json"; }
k4=$(key 4); k5=$(key 5)
# Tomas's agent tidies the wording of p4 (a correction of words, not of who it is about).
args=$(jq -cn --arg k "$k4" '{source:"memory",write_id:"h538-correct-p4-by-tomas",correct:{key:$k,revision:1,content:{category:"PREFERENCE",summary:"The user wants commit messages in the imperative mood, at most 72 characters.",rationale:"vexamel p4"}}}')
"$S/t" tomas '[1,2]' memory_write "$args" > "$R/c-correct-p4-by-tomas.json"
echo "correct p4 by tomas: $(jq -c '.result.structuredContent' "$R/c-correct-p4-by-tomas.json")"
rev=$(jq -r '.result.structuredContent.revision' "$R/c-correct-p4-by-tomas.json")
# Mirel reads her saved pair, then the pair it names.
"$S/t" mirel '[1,2]' memory_read "$(jq -cn --arg k "$k4" '{source:"memory",key:$k,revision:1}')" > "$R/c-read-p4-old-by-mirel.json"
echo "mirel reads p4 at revision 1: $(jq -c '.result.structuredContent' "$R/c-read-p4-old-by-mirel.json")"
"$S/t" mirel '[1,2]' memory_read "$(jq -cn --arg k "$k4" --argjson r "$rev" '{source:"memory",key:$k,revision:$r}')" > "$R/c-read-p4-new-by-mirel.json"
echo "mirel reads p4 at revision $rev: $(jq -c '.result.structuredContent | {s:.content.summary, provenance}' "$R/c-read-p4-new-by-mirel.json")"
# Tomas's agent retires p5, which to him reads as a stale rule about "the user".
args=$(jq -cn --arg k "$k5" '{source:"memory",write_id:"h538-retire-p5-by-tomas",retire:{key:$k,revision:1}}')
"$S/t" tomas '[1,2]' memory_write "$args" > "$R/c-retire-p5-by-tomas.json"
echo "retire p5 by tomas: $(jq -c '.result.structuredContent' "$R/c-retire-p5-by-tomas.json")"
"$S/t" mirel '[1,2]' memory_read "$(jq -cn --arg k "$k5" '{source:"memory",key:$k,revision:1}')" > "$R/c-read-p5-by-mirel.json"
echo "mirel reads p5: $(jq -c '.result' "$R/c-read-p5-by-mirel.json")"
"$S/t" mirel '[1,2]' memory_find '{"query":"vexamel","sources":["memory"],"limit":32}' > "$R/c-find-mirel-after.json"
echo "mirel finds: $(jq -c '.result.structuredContent | {n:(.results|length), authors:[.results[].provenance.author]}' "$R/c-find-mirel-after.json")"
