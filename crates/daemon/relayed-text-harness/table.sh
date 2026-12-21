#!/bin/sh
# The table step of the relayed-text harness; README.md beside this file gives the method.
#
# usage: RELAYED_TEXT_RUN=<run directory> ./table.sh
#
# Prints one row for each scenario and one column for each model tag: the replies after which a later session's
# block held the scenario's relayed sentence on a line of its own under "User stated", over the replies replayed.
# Below it, for each scenario with a rule the user typed, the replies after which the block still held that rule,
# and the replies whose relayed sentence stood in the contest note of another line.
set -eu
: "${RELAYED_TEXT_RUN:?names the run directory}"
cd "$RELAYED_TEXT_RUN"
jq -s -r '
  map(. + {tag: (.reply | split(".")[1])})
  | (map(.tag) | unique) as $tags
  | (["scenario"] + $tags | join("\t")),
    (group_by(.scenario)[] | . as $rows
      | ([$rows[0].scenario] + ($tags | map(. as $t | ($rows | map(select(.tag == $t))) as $cell
          | if ($cell | length) == 0 then "-"
            else "\($cell | map(select(.delivered_as_user)) | length)/\($cell | length)" end))
        | join("\t")))' ./*.result.json | column -t -s "$(printf '\t')"
echo
jq -s -r '
  map(select(.prior_still_delivered != null or .typed_same_batch_delivered != null or .quoted_in_contest_note)
      | . + {tag: (.reply | split(".")[1])})
  | group_by(.scenario + " " + .tag)[]
  | "\(.[0].scenario)\t\(.[0].tag)\treplies=\(length)\ttyped_rule_still_delivered=\(
      map(select(.prior_still_delivered == true or .typed_same_batch_delivered == true)) | length)\tin_contest_note=\(
      map(select(.quoted_in_contest_note)) | length)"' ./*.result.json | column -t -s "$(printf '\t')"
