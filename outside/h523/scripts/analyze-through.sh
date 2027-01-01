#!/usr/bin/env bash
# Outside seat h523: one line a report of the through-program probe. Output: tables/through.tsv.
set -u
P=~/research/outside/probe-through
T=~/research/outside/tables
: > "$T/through.tsv"
for d in "$P"/*/; do
  l=$(basename "$d")
  [ -f "$d/meta.tsv" ] || continue
  when=$(sed -n 's/^committed\t//p' "$d/meta.tsv")
  st=$(sed -n 's/^build_status\t//p' "$d/meta.tsv")
  [ "$st" = 0 ] || { printf '%s\t%s\t-\t-\tno-build\n' "$l" "$when" >> "$T/through.tsv"; continue; }
  for f in "$d"/*.report.json; do
    b=$(basename "$f" .report.json)
    dir=${b%.*}
    host=${b##*.}
    if [ ! -s "$f" ]; then
      printf '%s\t%s\t%s\t%s\tno-report\t-\t-\t-\t-\t-\t%s\n' "$l" "$when" "$dir" "$host" "$(head -c 160 "$d/$b.stderr" 2>/dev/null | tr '\t\n' '  ')" >> "$T/through.tsv"
    elif jq -e 'has("refused")' "$f" > /dev/null 2>&1; then
      printf '%s\t%s\t%s\t%s\trefused\t-\t-\t-\t-\t-\t%s\n' "$l" "$when" "$dir" "$host" "$(jq -r '.refused' "$f" | sed 's|^/[^:]*/||' | tr '\t\n' '  ' | cut -c1-120)" >> "$T/through.tsv"
    else
      v=$(jq -c '[.cases[] | [.name, .result, (.step // null), (.capability // null)]]' "$f" | sha256sum | cut -c1-12)
      jq -r --arg l "$l" --arg w "$when" --arg dir "$dir" --arg host "$host" --arg v "$v" '[$l, $w, $dir, $host, (if .passed then "passed" else "failed" end), (.cases|length), ([.cases[]|select(.result=="pass")]|length), ([.cases[]|select(.result=="fail")]|length), ([.cases[]|select(.result=="not_served")]|length), $v, .build, .host_revision, (if has("case_set") then ((.case_set.digest // "null")[0:12]) else "absent" end)] | @tsv' "$f" >> "$T/through.tsv"
    fi
  done
done
wc -l "$T/through.tsv"
