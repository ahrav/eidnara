#!/bin/bash
# Outside seat h414: the result of each shared-case file in the reports of a records directory, one line a file and
# one column a report, with what a case that was not served lacked and the step at which a failed case failed.
#   shared.sh <records dir> <report name without .json>...
fixtures=$(cd "$(dirname "$0")/../../.." && pwd)/crates/portable-conformance
records=$1; shift
printf 'file'; for report in "$@"; do printf '\t%s' "$report"; done; printf '\n'
for file in "$fixtures"/fixtures/shared-case-*.json "$fixtures"/fixtures-version-2/shared-case-*.json; do
  directory=release; case $file in */fixtures-version-2/*) directory=version-2;; esac
  name=$(jq -r .name "$file")
  printf '%s/%s' "$directory" "$(basename "$file" .json)"
  for report in "$@"; do
    case $report in "$directory".*) ;; *) printf '\t-'; continue;; esac
    jq -r --arg name "$name" '[.cases[] | select(.name == $name)][0] |
      if . == null then "absent"
      elif .result == "not_served" then "not served (" + (.capability | if .version then "version \(.version)" else "\(.operation) on \(.source)" end) + ")"
      elif .result == "fail" then "FAIL at step \(.step)"
      else .result end' "$records/$report.json" | tr -d '\n' | sed 's/^/\t/'
  done
  printf '\n'
done
