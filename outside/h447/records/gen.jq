# The generated histories by where the expected statement stands and how many of the query's words it holds.
def cnt(f): map(select(f)) | length;
group_by([.stands_in, .words]) | map({stands_in: .[0].stands_in, words: .[0].words, n: length,
  tip: cnt(.resumed.meets), listing: cnt(.listed.holds), mark: cnt(.marked.holds), clean: cnt(.clean.meets),
  other: (map(.marked.made_other) | add)}) | .[] |
"| \(.stands_in) | \(.words // "-") | \(.n) | \(.tip) | \(.listing) | \(.mark) | \(.clean) | \(.other) |"
