#!/bin/bash
# Seat h686: the cells side by side, one line a cell and a capability.
S=/data/tsw/tmp/h686.6ZSzto
for c in "$@"; do
jq -r '
def t($name): (.steps[] | select(.turn != null and (.step | startswith($name))));
def ans($name): ([t($name) | .answered] | first // "NO TURN") | gsub("\n";" ");
def calls($k): (.callsByCaller[$k] // 0);
"== \(.cell): \(.harness) \(.harnessVersion), node \(.node)",
"  tools, first request: \([t("hello") | .modelWasSent[0].eidnaraTools // []] | first | join(",")) (all tools \([t("hello") | .modelWasSent[0].tools // [] | length] | first)); last request of S2: \([t("the tool") | .modelWasSent[0].eidnaraTools // []] | first | join(","))",
"  told at S1 open: \([.steps[] | select(.step=="S1 opened") | .toldAtOpen[] | select(test("setStatus") | not)] | tostring | .[0:700])",
"  told unasked, all turns: \([.steps[] | select(.turn != null) | .toldUnasked[]?] + [.fold.turns[]?.toldUnasked[]?] | unique | tostring | .[0:1600])",
"  write: \(ans("tool write") | .[0:150])",
"  search 1: \(ans("search 1") | .[0:60]) ... has tamarisk: \(ans("search 1") | test("tamarisk"))",
"  note: \(ans("note") | .[0:80]); to-do: \(ans("to-do") | .[0:90])",
"  capture: memory_capture calls \(calls("memory_capture")); block in S3 first request \([t("typed rule R4") | .modelWasSent[0].blockBytes] | first) bytes (\([t("typed rule R4") | .modelWasSent[0].blockHas] | first)); block in S2 first request \([t("next session") | .modelWasSent[0].blockBytes] | first) bytes (\([t("next session") | .modelWasSent[0].blockHas] | first)); capture rows: \(.rows.captureJobs | gsub("\n";" / ") | gsub("\t";" "))",
"  fold: at long turn \(.fold.foldedAtLongTurn); long turns \(.fold.turns | length); request bytes \([.fold.turns[].requests[]?.bytes] | tostring); history_summarizer calls \(calls("history_summarizer")); memory_classifier calls \(calls("memory_classifier")); pi_compaction \(calls("pi_compaction")); oc_compaction \(calls("oc_compaction")); segments rows: \(.rows.historySegments | gsub("\t";" ") | .[0:80])",
"  long answers: \([.fold.turns[].answerHead | .[0:60]] | unique | tostring | .[0:500])",
"  reduce: \(ans("the agent") | .[0:120])",
"  later session: search 3 has tamarisk: \(ans("search 3") | test("tamarisk")); by id: \(ans("the tool") | .[0:170])",
"  calls by caller: \(.callsByCaller | tostring)",
"  doctor: \(.doctor | split("\n") | map(select(test("WARN|FAIL|Summary"))) | map(.[0:330]) | join(" // ") | .[0:1800])"
' $S/out/$c.json
done
