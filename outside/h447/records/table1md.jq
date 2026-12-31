# Table 1: one row a kind of history, from the records of the two worlds (plain first, then ahead), four histories a kind.
def rows(w): map(select(.ahead_world == w));
def cnt(f): map(select(f)) | length;
group_by(.kind) | map({
  kind: .[0].kind, stands_in: .[0].stands_in, words: .[0].words,
  tip: (rows(false) | cnt(.resumed.meets)),
  listing: (rows(false) | cnt(.listed.holds)),
  mark_plain: (rows(false) | cnt(.marked.holds)),
  mark_ahead: (rows(true) | cnt(.marked.holds)),
  clean: (rows(false) | cnt(.clean.meets)),
  other_plain: (rows(false) | map(.marked.made_other) | add),
  other_ahead: (rows(true) | map(.marked.made_other) | add),
  tip_a: (rows(true) | cnt(.resumed.meets)),
  listing_a: (rows(true) | cnt(.listed.holds)),
  clean_a: (rows(true) | cnt(.clean.meets))
}) | sort_by(.kind) | .[] |
"| \(.kind) | \(.stands_in) | \(.words // "-") | \(.tip) | \(.listing) | \(.mark_plain) | \(.mark_ahead) | \(.clean) | \(.other_plain) / \(.other_ahead) |"
