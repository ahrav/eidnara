# The table of the 64 histories of the named kinds, one row a kind, in the order of the instrument's list.
def short:
  if . == "fire each kiln glaze at the amber mark" then "the decision"
  elif . == "fire each kiln glaze at the cobalt mark" then "the correction"
  elif . == "every glaze firing goes to the cobalt mark from now on" then "the correction"
  elif . == "the cobalt mark is where each firing stops from now on" then "the correction"
  elif . == "keep the kiln glaze buckets on the lower shelf" then "the other subject's record"
  elif startswith("no result") then
    (if contains("only a record marked") then "no result (only a record marked `inferred` is left)"
     elif contains("the Find named no result") then "no result (the Find named no result)"
     else . end)
  else . end;
[inputs] as $all
| ($all | map(.kind) | reduce .[] as $k ([]; if index($k) then . else . + [$k] end)) as $order
| $order[] as $k
| ($all | map(select(.kind == $k))) as $rows
| [ $k,
    ($rows | length),
    ($rows | map(select(.same)) | length),
    ($rows[0].expected | short),
    (($rows | map(.resumed.shows | short) | unique | join(" / ")) + ", told `" + ($rows | map(.resumed.told) | unique | join(",")) + "`"),
    ($rows | map(select(.resumed.meets)) | length),
    ($rows | map(.clean.shows | short) | unique | join(" / ")),
    ($rows | map(select(.clean.meets)) | length),
    ($rows | map(select(.listed.holds)) | length),
    ($rows | map(.listed.since | map(short) | join(" + ")) | unique | join(" / ") | if . == "" then "nothing" else . end)
  ] | "| " + (map(tostring) | join(" | ")) + " |"
