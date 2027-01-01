#!/usr/bin/env bash
# Outside seat h523: from the probe's reports, one line a (suite commit, directory, mode): what the report names and a
# digest of its verdicts. Output: ~/research/outside/tables/whole.tsv and each.tsv.
set -u
P=~/research/outside/probe
T=~/research/outside/tables
mkdir -p "$T"
: > "$T/whole.tsv"
: > "$T/each.tsv"
for d in "$P"/*/; do
  l=$(basename "$d")
  [ -f "$d/meta.tsv" ] || continue
  commit=$(sed -n 's/^commit\t//p' "$d/meta.tsv")
  when=$(sed -n 's/^committed\t//p' "$d/meta.tsv")
  st=$(sed -n 's/^build_status\t//p' "$d/meta.tsv")
  suite=$(sed -n 's/^suite_src_sha256\t//p' "$d/meta.tsv")
  contract=$(sed -n 's/^contract_src_sha256\t//p' "$d/meta.tsv")
  for f in "$d"/*.report.json; do
    [ -f "$f" ] || continue
    b=$(basename "$f" .report.json)
    dir=${b%.*}
    mode=${b##*.}
    if jq -e 'has("refused")' "$f" > /dev/null 2>&1; then
      reason=$(jq -r '.refused' "$f" | sed 's|^/[^:]*/||' | tr '\t\n' '  ' | cut -c1-160)
      v=$(printf 'refused %s' "$reason" | sha256sum | cut -c1-12)
      printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t%s\t%s\n' "$l" "${commit:0:10}" "$when" "${suite:0:12}" "${contract:0:12}" "$dir" "$mode" "$v" "$reason" >> "$T/whole.tsv"
    else
      v=$(jq -c '[.cases[] | [.name, .result, (.step // null), (.capability // null)]]' "$f" | sha256sum | cut -c1-12)
      jq -r --arg l "$l" --arg c "${commit:0:10}" --arg w "$when" --arg s "${suite:0:12}" --arg k "${contract:0:12}" --arg dir "$dir" --arg mode "$mode" --arg v "$v" '[$l, $c, $w, $s, $k, $dir, $mode, (if .passed then "passed" else "failed" end), (.cases|length), ([.cases[]|select(.result=="pass")]|length), ([.cases[]|select(.result=="fail")]|length), ([.cases[]|select(.result=="not_served")]|length), .contract_version, .build, (if has("program") then (.program|tostring) else "absent" end), (if has("bound_versions") then (.bound_versions|tostring) else "absent" end), (if has("case_set") then ((.case_set.digest // "null")[0:12]) else "absent" end), $v, .host_revision] | @tsv' "$f" >> "$T/whole.tsv"
    fi
  done
  for f in "$d"/*.each.tsv; do
    [ -f "$f" ] || continue
    b=$(basename "$f" .each.tsv)
    dir=${b%.*}
    mode=${b##*.}
    awk -F'\t' -v l="$l" -v dir="$dir" -v mode="$mode" '{
      v = "?"
      if ($2 == "refused") v = "refused"
      else if ($3 ~ /"result":"pass"/) v = "pass"
      else if ($3 ~ /"result":"not_served"/) v = "not_served"
      else if ($3 ~ /"result":"fail"/) { v = "fail"; if (match($3, /"step":[0-9]+/)) v = v "@" substr($3, RSTART+7, RLENGTH-7) }
      print l "\t" dir "\t" mode "\t" $1 "\t" v
    }' "$f" >> "$T/each.tsv"
  done
done
wc -l "$T/whole.tsv" "$T/each.tsv"
