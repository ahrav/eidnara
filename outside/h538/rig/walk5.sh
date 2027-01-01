#!/usr/bin/env bash
# Walk 5: one Find of each person over her own shelf and the workspace's together.
set -euo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
reader() { # tag principal versions
  local tag=$1 who=$2 versions=$3
  "$S/t" "$who" "$versions" memory_find '{"query":"vexamel","sources":["memory"],"limit":32}' > "$R/e-find-$tag.json"
  echo "== $tag: find as $who under $versions: $(jq -c '.result.structuredContent | {results:(.results|length), sources}' "$R/e-find-$tag.json")"
  echo "   blocks behind the answer: $(jq -c '[.result.content[1:][].text]' "$R/e-find-$tag.json")"
  jq -c '.result.structuredContent.results[]' "$R/e-find-$tag.json" > "$R/e-find-$tag.results"
  local i=0
  while IFS= read -r found; do
    i=$((i+1))
    "$S/t" "$who" "$versions" memory_read "$(jq -c '{source, key, revision}' <<<"$found")" > "$R/e-read-$tag-$i.json"
    echo "   $(jq -c '.provenance // {}' <<<"$found") | $(jq -c '.result.structuredContent | [.content.rationale, .content.summary, (.provenance|{scope,author,applies_to,source_kind,lineage,label})]' "$R/e-read-$tag-$i.json")"
  done < "$R/e-find-$tag.results"
}
reader mirel-v2 mirel '[1,2]'
reader tomas-v2 tomas '[1,2]'
reader mirel-v1 mirel '[1]'
reader me-v2 me '[1,2]'
