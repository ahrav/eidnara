# One row a kind of history: how many of its histories ended alike in the resumed task and the clean run, and how many
# of each printed what the person expects.
[inputs] | group_by(.kind) | map({
  kind: .[0].kind,
  n: length,
  same: (map(select(.same)) | length),
  resumed_meets: (map(select(.resumed.meets)) | length),
  clean_meets: (map(select(.clean.meets)) | length),
  told: (map(.resumed.told) | unique | join(",")),
  resumed_shows: (map(.resumed.shows) | unique | join(" / ")),
  clean_shows: (map(.clean.shows) | unique | join(" / ")),
  expected: (map(.expected) | unique | join(" / "))
}) | .[] | [.kind, .n, .same, .resumed_meets, .clean_meets, .told, .expected, .resumed_shows, .clean_shows] | @tsv
