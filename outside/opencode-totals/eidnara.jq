# Row 3 and row 5 of an Eidnara record, one line per carrier and one per pass.
def yes: if . then "yes" else "NO" end;
def served: capture("served_from=(?<from>\\S+)").from;
def pass:
  "summary-as-control=\((.summary.testAfter != null and .summary.testAfter == .summary.controlAfter) | yes)"
  + " prefix-held test=\(.prefixOfTheSameSession.test.held | yes) control=\(.prefixOfTheSameSession.control.held | yes)"
  + " request-same-as-control=\(.requestAgainstControl.equal | yes)"
  + " bytes=\(.requestAgainstControl.test.bytes)/\(.requestAgainstControl.control.bytes)"
  + " served-from test=\(.passLine.test | served) control=\(.passLine.control | served)"
  + " refused=\(.daemon.test.passesRejected)"
  + (if .failureLine and (.passLine.test | served) == "raw" then " (\(.failureLine))" else "" end);
def unit: "tag=\(.test.tag) sentinel-served=\(.test.dropSentinelServed | yes)";
to_entries[] | select(.value | type == "object" and has("carrier")) | .key as $row | .value |
  "\($row) carrier=\(.carrier) on=\(.partOn.role) pressure-turns=\(.ready.pressureTurns)"
  + " summary-bytes=\(.ready.summary.test.bytes) summaries-published=\(.ready.daemon.test.summariesPublished)"
  + " same-as-control-before=\(.ready.requestAgainstControl.equal | yes)"
  + (if .frozen then " frozen-unit-before-the-part \(.frozen | unit)" else "" end)
  + " patch=\(.patchStatus) rise-is-the-figure=\(.total.riseIsTheFigure | yes)",
  "  pass behind the part:    \(.passBehindThePart | pass)",
  (if .frozenBehindThePart then
    "  frozen unit behind the part: \(.frozenBehindThePart | unit) on-the-carrying-message=\(.partOn.frozenLater | yes)"
  else empty end),
  "  pass behind the restart: \(.passBehindTheRestart | pass)",
  (if .repair then
    "  part deleted (\(.repair.deleteStatus)), total \(.repair.total.store.cost): \(.repair.passBehindTheRemoval | pass)"
  else empty end)
