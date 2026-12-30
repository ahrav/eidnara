#!/bin/bash
# Seat h321: the facts of one run, one line a step. bash facts.sh <person> <place> [width]
S=/data/tsw/tmp/h321.B1pic7
f=$S/out/acts-$1-$2.json
wd=${3:-330}
jq -r --argjson wd "$wd" '
def one: gsub("\\s+"; " ") | .[0:$wd];
.steps[] |
  if (.step|test("^A[0-9]")) then "\(.at) \(.step) [exit \(.exit)] :: \((.said // "")|one)"
  elif (.step|test(": opened$")) then "\(.at) \(.step) :: on=\(.eidnaraOn) block=\(.firstRequest.block) tools=\(.firstRequest.tools) rules=\(.firstRequest.rules|length) (\(.firstRequest.rules|join(","))) :: told: \((.toldAtOpen // [])|join(" || ")|one) :: stderr: \((.stderrAtOpen // "")|one)"
  elif (.step|test("COUNT")) then "\(.at) \(.step) :: \(.count)"
  elif (.step|test("FOLD")) then "\(.at) \(.step) :: on=\(.eidnaraOn) foldedAtTurn=\(.foldedAtTurn) summarizerCalls=\(.summarizerCalls)"
  elif (.step|test("^wait")) then "\(.at) \(.step) :: \(.extractorNamed) of \(.of)"
  elif (.step|test("DID NOT OPEN|a step failed")) then "\(.at) \(.step) :: \((.error // "")|one)"
  elif (.step|test("eidnara-status$")) then "\(.at) \(.step) :: \((.said // "")|one)"
  elif (.step|test("a search")) then "\(.at) \(.step) :: \((.answered // "")|one)"
  elif (.step|test("a typed rule|typed message")) then "\(.at) \(.step) :: answered: \((.answered // "")|.[0:80]) :: toldUnasked: \((.toldUnasked // [])|join(" || ")|one)"
  elif (.step|test(": closed$")) then "\(.at) \(.step) :: calls=\(.calls|tostring) :: told: \((.toldInAll // [])|join(" || ")|one)"
  else empty end' "$f"
