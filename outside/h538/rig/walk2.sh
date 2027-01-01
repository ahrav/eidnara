#!/usr/bin/env bash
# Walk 2: what each reader is given of the eight sentences: a Find for the marker word and a Read of each result.
set -euo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
reader() { # tag principal versions
  local tag=$1 who=$2 versions=$3
  "$S/t" "$who" "$versions" memory_find '{"query":"vexamel","sources":["memory"],"limit":32}' > "$R/b-find-$tag.json"
  echo "== $tag: find as $who under $versions: $(jq -c '.result.structuredContent | {results:(.results|length), sources}' "$R/b-find-$tag.json")"
  jq -c '.result.structuredContent.results[]' "$R/b-find-$tag.json" > "$R/b-find-$tag.results"
  local i=0
  while IFS= read -r found; do
    i=$((i+1))
    local args
    args=$(jq -c '{source, key, revision}' <<<"$found")
    "$S/t" "$who" "$versions" memory_read "$args" > "$R/b-read-$tag-$i.json"
    jq -c '.result.structuredContent | {s:.content.summary, r:.content.rationale, provenance}' "$R/b-read-$tag-$i.json"
  done < "$R/b-find-$tag.results"
}
reader mirel-v2 mirel '[1,2]'
reader tomas-v2 tomas '[1,2]'
reader tomas-v1 tomas '[1]'
reader me-v2 me '[1,2]'
