#!/usr/bin/env bash
# back.sh REQUESTFILE ANSWERFILE: says whether each host_records result of the answer holds the key and the revision
# of a candidate of the request, compared as decoded values.
jq -rn --slurpfile req "$1" --slurpfile ans "$2" '
  ($req[0].find.candidates // [] | map([.key,.revision])) as $sent
  | ([$ans[0].results[]? | select(.source=="host_records") | [.key,.revision]]) as $back
  | if ($back|length)==0 then "-" elif ($back - $sent | length)==0 then "yes, \($back|length) of \($back|length)" else "NO: \($back - $sent|length) differ" end' 2>/dev/null || echo "-"
