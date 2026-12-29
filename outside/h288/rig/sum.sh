#!/bin/bash
# One line a telling from out/<cell>.json: the value each step held (R the old decision, M the correction).
S=/data/tsw/tmp/h288.RugW
for f in "$@"; do
  jq -r '
    def st(n): (.steps[] | select(.step|startswith(n)));
    [ .cell,
      "S1list=" + ((st("S1").listHas) // "?"),
      "S2=" + ((st("S2").has) // "?"),
      "S3ans=" + ((st("S3").answerHas) // "?") + " blk=" + (([st("S3").requests[]?.blockHas] | join(",")) // "?"),
      "S4list=" + ((st("S4").listHas) // "?") + " ids=" + ((st("S4").ids|length|tostring) // "?"),
      "S5=" + (([.steps[] | select(.step|startswith("S5")) | select(.step != "S5b daemon start") | (.has + "/" + (.status|tostring))] | join(" ")) // "?"),
      "S6ans=" + ((st("S6").answerHas) // "?") + " blk=" + (([st("S6").requests[]?.blockHas] | join(",")) // "?") + " list=" + ((st("S6").listHas) // "?"),
      "right@" + (.secsToRightResult|tostring) + "s total=" + (.totalSecs|tostring) + "s",
      (if ([.steps[]|select(.step=="FAILED")]|length) > 0 then "FAILED: " + ([.steps[]|select(.step=="FAILED")|.error][0][0:200]) else "" end)
    ] | join(" | ")' "$f"
done
