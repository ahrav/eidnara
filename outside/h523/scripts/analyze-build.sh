#!/usr/bin/env bash
# Outside seat h523: one line a report of the build probe: what the report names and a digest of its verdicts.
# Output: tables/build.tsv.
set -u
P=~/research/outside/${1:-probe-build}
T=~/research/outside/tables
mkdir -p "$T"
O=$T/${2:-build.tsv}
: > "$O"
for d in "$P"/*/; do
  l=$(basename "$d")
  [ -f "$d/meta.tsv" ] || continue
  commit=$(sed -n 's/^commit\t//p' "$d/meta.tsv")
  when=$(sed -n 's/^committed\t//p' "$d/meta.tsv")
  st=$(sed -n 's/^build_status\t//p' "$d/meta.tsv")
  if [ "$st" != 0 ]; then
    printf '%s\t%s\t%s\t-\tno-build(%s)\n' "$l" "${commit:0:10}" "$when" "$st" >> "$O"
    continue
  fi
  for f in "$d"/*.report.json; do
    [ -f "$f" ] || continue
    dir=$(basename "$f" .report.json)
    if [ ! -s "$f" ]; then
      printf '%s\t%s\t%s\t%s\tno-report\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t%s\n' "$l" "${commit:0:10}" "$when" "$dir" "$(head -c 200 "$d/$dir.stderr" 2>/dev/null | tr '\t\n' '  ')" >> "$O"
    elif jq -e 'has("refused")' "$f" > /dev/null 2>&1; then
      reason=$(jq -r '.refused' "$f" | sed 's|^/[^:]*/||' | tr '\t\n' '  ' | cut -c1-160)
      v=$(printf 'refused %s' "$reason" | sha256sum | cut -c1-12)
      printf '%s\t%s\t%s\t%s\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t%s\t%s\n' "$l" "${commit:0:10}" "$when" "$dir" "$v" "$reason" >> "$O"
    else
      v=$(jq -c '[.cases[] | [.name, .result, (.step // null), (.capability // null)]]' "$f" | sha256sum | cut -c1-12)
      jq -r --arg l "$l" --arg c "${commit:0:10}" --arg w "$when" --arg dir "$dir" --arg v "$v" '[$l, $c, $w, $dir, (if .passed then "passed" else "failed" end), (.cases|length), ([.cases[]|select(.result=="pass")]|length), ([.cases[]|select(.result=="fail")]|length), ([.cases[]|select(.result=="not_served")]|length), .contract_version, (.build[0:12]), (if has("program") then ((.program // "null")[0:12]) else "absent" end), (if has("bound_versions") then (.bound_versions|tostring) else "absent" end), (if has("case_set") then ((.case_set.digest // "null")[0:12]) else "absent" end), $v, .host_revision] | @tsv' "$f" >> "$O"
    fi
  done
done
wc -l "$O"
