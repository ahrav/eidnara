# Three rules for what a second start shows of the records that its saved query names since the first half: each of them
# (any), those that the query names ahead of the task's record (ahead), and those whose wording is at least half that of
# the task's record (alike). For each rule: the histories whose result holds what the person expects, in the task's record
# or among the records shown, and the histories in which a shown record is not the expected text.
def shown($h; $rule):
  [range(0; $h.listed.since | length) as $i
   | {text: $h.listed.since[$i], alike: $h.listed.alike[$i]}
   | select($rule == "any" or ($rule == "alike" and .alike >= 50)
            or ($rule == "ahead" and (.text as $t | $h.listed.since_ahead | index($t)) != null))
   | .text];
def row($rows):
  {n: ($rows | length),
   resumed: ($rows | map(select(.resumed.meets)) | length),
   clean: ($rows | map(select(.clean.meets)) | length)}
  + (reduce ("any", "ahead", "alike") as $rule ({};
      . + {("holds_" + $rule): ($rows | map(. as $h | select($h.listed.meets or (shown($h; $rule) | index($h.expected)) != null)) | length),
           ("other_" + $rule): ($rows | map(. as $h | select(shown($h; $rule) | any(. != $h.expected))) | length)}));
[inputs] as $all
| ($all | group_by(if $group == "kind" then .kind else [.stands_in, .words] end))
| map(row(.) + {key: (.[0] | if $group == "kind" then .kind else (.stands_in + ", " + ((.words // "-")|tostring) + " of the query's words") end)})
| (. + [row($all) + {key: "all"}])[]
| [.key, .n, .resumed, .clean, .holds_any, .other_any, .holds_ahead, .other_ahead, .holds_alike, .other_alike] | @tsv
