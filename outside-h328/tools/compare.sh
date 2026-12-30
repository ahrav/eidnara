#!/bin/sh
# compare.sh <run.json> <phase A> <phase B>: the readers' answers of two probes side by side, where they differ,
# each with what the difference is: came back (A gave nothing, B gives), went missing (A gave, B answers with
# nothing), refused (B gives no answer and says why), other. The cells of the index (F) and the counts are left out
# unless a third argument is given.
run=$1; a=$2; b=$3; all=${4:-}
jq -r --arg a "$a" --arg b "$b" --arg all "$all" '
  def gives: test("served$|^its words$|^the text$|^yes$");
  def nothing: test("nothing$|^no row|^no \\(|^the marker$");
  def refused: test("^terminal|^\\? |^no answer");
  (to_entries | map(select(.key | endswith("probe=" + $a))) | .[0].value) as $A
  | (to_entries | map(select(.key | endswith("probe=" + $b))) | .[0].value) as $B
  | [ $A | keys[] | select(($all != "") or test("^(Q|Q2|Q-remote|K-id|K-words|E|C) ")) ] as $keys
  | [ $keys[] | {k: ., a: $A[.], b: ($B[.] // "(not asked)")} | select(.a != .b)
      | .what = (if (.a|nothing) and (.b|gives) then "CAME BACK"
                 elif (.a|gives) and (.b|nothing) then "went missing"
                 elif (.b|refused) then "refused"
                 else "other" end) ] as $rows
  | ($rows | group_by(.what) | map("\(.[0].what): \(length)") | join(", ")) as $summary
  | "\($a) -> \($b): \($keys|length) answers, \($rows|length) differ" + (if ($rows|length) > 0 then " (" + $summary + ")" else "" end),
    ($rows[] | "  \(.what)\t\(.k)\t\(.a)\t=>\t\(.b)")
' "$run"
