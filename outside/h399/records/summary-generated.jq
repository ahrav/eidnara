# The generated histories by where the statement that the person expects stands: in the decision's own record, in a
# record of its own (with how many of the query's two words it holds), or in no record. For each class: the histories,
# those in which the resumed task and a clean run ended alike, and those in which each arm's result is what the person
# expects (`holds`: in the listing task's record or among those that it names since; `other`: it names a record since
# that is not the expected text).
[inputs] | group_by([.stands_in, .words]) | map({
  stands_in: .[0].stands_in, words: .[0].words, n: length,
  same: (map(select(.same)) | length),
  resumed: (map(select(.resumed.meets)) | length),
  clean: (map(select(.clean.meets)) | length),
  listed_record: (map(select(.listed.meets)) | length),
  listed_holds: (map(select(.listed.holds)) | length),
  listed_other: (map(. as $h | select(any($h.listed.since[]; . != $h.expected))) | length)
}) | .[] | [.stands_in, .words, .n, .same, .resumed, .clean, .listed_record, .listed_holds, .listed_other] | @tsv
