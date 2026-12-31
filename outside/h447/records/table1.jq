# One row a kind of history: how many of its histories ended with the expected statement in each arm's output.
group_by(.kind) | map({
  kind: .[0].kind,
  n: length,
  tip: (map(select(.resumed.meets)) | length),
  listing: (map(select(.listed.holds)) | length),
  mark: (map(select(.marked.holds)) | length),
  clean: (map(select(.clean.meets)) | length),
  mark_other: (map(.marked.made_other) | add),
  mark_cut: (map(select(.marked.cut)) | length),
  stands_in: .[0].stands_in,
  words: .[0].words
}) | sort_by(.kind) | .[] | [.kind, .stands_in, (.words|tostring), .n, .tip, .listing, .mark, .clean, .mark_other, .mark_cut] | @tsv
