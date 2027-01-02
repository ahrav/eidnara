#!/bin/bash
# Seat h686: one cell's day in short. Usage: brief.sh <cell>
S=/data/tsw/tmp/h686.6ZSzto
f=$S/out/$1.json
jq -r '
def head($n): (. // "") | tostring | gsub("\n";" ") | .[0:$n];
"CELL \(.cell): \(.harness) \(.harnessVersion) on node \(.node); began \(.began), ended \(.ended // "not ended"); turns \(.turns // "-")",
"user file: \(.userFile | gsub("\n";" ") | .[0:300])",
( .steps[] | select(.step=="S1 opened") | "S1 told at open: \(.toldAtOpen | tostring | .[0:1500])", "S1 stderr at open: \(.stderrAtOpen | head(600))" ),
( .steps[] | select(.turn != null) | "T\(.turn) \(.session) [\(.step | .[0:70])] tools=\((.modelWasSent[0].eidnaraTools // []) | join(",")) alltools=\((.modelWasSent[0].tools // []) | length) block=\(.modelWasSent[0].blockBytes // "-")(\(.modelWasSent[0].blockHas // "")) marks=\(.modelWasSent[0].summaryMarks // "-") own=\([.ownCalls[].caller] | group_by(.) | map("\(.[0])x\(length)") | join(",")) told=\(.toldUnasked | tostring | .[0:400]) => \(.answered | head(330))" ),
"FOLD at long turn \(.fold.foldedAtLongTurn // "-"); long turns \(.fold.turns | length); request bytes \([.fold.turns[].requests[]?.bytes] | tostring); marks \([.fold.turns[].requests[]?.summaryMarks] | tostring)",
"FOLD own calls: \([.fold.turns[].ownCalls[]?.caller] | group_by(.) | map("\(.[0])x\(length)") | join(","))",
"FOLD told unasked: \([.fold.turns[].toldUnasked[]?] | unique | tostring | .[0:1500])",
"FOLD answers: \([.fold.turns[].answerHead] | map(.[0:40]) | tostring | .[0:500])",
( .steps[] | select(.step | test("eidnara-status|memory-mark list")) | "CMD \(.session) \(.typed): \(.said | head(2600))" ),
( .steps[] | select(.step | test(" wait: ")) | "WAIT \(.session): \([.ownCalls[].caller] | group_by(.) | map("\(.[0])x\(length)") | join(","))" ),
"CALLS by caller: \(.callsByCaller | tostring)",
"AGENTS: \(.agentsByCaller | to_entries | map("\(.key): \(.value | keys | map(.[-50:]) | join(" | "))") | join(" ;; ") | .[0:900])",
"ROWS: \(.rows | tostring | .[0:600])",
"WORDS on disk: \(.store.byWord | to_entries | map("\(.key)=\(.value | length) files") | join(", "))",
"DOCTOR: \(.doctor | split("\n") | map(select(test("WARN|FAIL|daemon|copy|Pi [0-9]|OpenCode [0-9]|Summary"))) | join(" // ") | .[0:2500])",
"PI-RUNNER: \(.piRunner | head(500))"
' "$f"
