# One row a kind of history, over its four histories (a checkout and a folder, each with the daemon restarted and not):
# how many ended alike in the resumed task and the clean run, and how many of each arm printed what the person expects.
# `holds`: the listing task's result holds the expected text, in its record or among those named since. `other`: it
# names a record since that is not the expected text.
[inputs] | group_by(.kind) | map({
  kind: .[0].kind,
  n: length,
  same: (map(select(.same)) | length),
  resumed: (map(select(.resumed.meets)) | length),
  clean: (map(select(.clean.meets)) | length),
  listed_record: (map(select(.listed.meets)) | length),
  listed_holds: (map(select(.listed.holds)) | length),
  listed_other: (map(. as $h | select(any($h.listed.since[]; . != $h.expected))) | length),
  told: (map(.resumed.told) | unique | join(",")),
  since: (map(.listed.since | join(" + ")) | unique | join(" / "))
}) | .[] | [.kind, .n, .same, .resumed, .clean, .listed_record, .listed_holds, .listed_other, .told, .since] | @tsv
