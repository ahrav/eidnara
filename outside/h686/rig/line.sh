#!/bin/bash
# Seat h686: one line of figures a cell, for laying two runs of a cell side by side. Usage: line.sh <cell>...
S=/data/tsw/tmp/h686.6ZSzto
for c in "$@"; do
jq -r '
def t($name): (.steps[] | select(.turn != null and (.step | startswith($name))));
def ans($name): ([t($name) | .answered] | first // "NO TURN") | gsub("\n";" ");
def calls($k): (.callsByCaller[$k] // 0);
"\(.cell)\ttools=\([t("hello") | .modelWasSent[0].eidnaraTools // []] | first | length)/\([t("hello") | .modelWasSent[0].tools // [] | length] | first)\twrite=\(ans("tool write") | test("\"outcome\":\"applied\""))\tfound1=\(ans("search 1") | test("tamarisk"))\tnote=\(ans("note") | test("Saved session note"))\ttodo=\(ans("to-do") | test("orlaith"))\tcapture=\(calls("memory_capture"))\tblockS3=\([t("typed rule R4") | .modelWasSent[0].blockBytes] | first)\tblockS2=\([t("next session") | .modelWasSent[0].blockBytes] | first)(\([t("next session") | .modelWasSent[0].blockHas] | first))\tfold=\(.fold.foldedAtLongTurn)/\(.fold.turns | length)\tsumm=\(calls("history_summarizer"))\tcompact=\(calls("pi_compaction") + calls("oc_compaction"))\tfound3=\(ans("search 3") | test("tamarisk"))\tbyid=\(ans("the tool") | test("tamarisk"))\treduce=\(ans("the agent") | .[0:34])\tconv=\(calls("conversation"))\trows=\(.rows.captureJobs | gsub("\n";"/") | gsub("\t";" "))\tdoctor=\(.doctor | split("\n") | map(select(test("Summary"))) | first | gsub("[^A-Z0-9 /]";"") | .[0:40])"
' $S/out/$c.json
done
