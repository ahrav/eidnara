#!/bin/bash
# Seat h297: one line a pressure run: the summary requests that were refused, their bytes, the summary requests that
# were answered, the typed turns and how many of them took 2.5 s or longer, and the notices.
S=/data/tsw/tmp/h297.dUkrDc
cd "$S/runs" || exit 1
for r in "$@"; do
  refused=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold" and .status!=200 and .outcome!="arrived")|.seq' $r/meter.jsonl | wc -l)
  ok=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold" and .status==200 and .outcome=="answered")|.seq' $r/meter.jsonl | wc -l)
  bytes=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold" and .status!=200)|.requestBytes' $r/meter.jsonl | awk '{s+=$1} END {print s+0}')
  slow=$(grep -E "full window|behind the refusal" $r/driver.log | sed -E 's/.* ([0-9]+) ms.*/\1/' | awk '$1>=2500 {n++} END {print n+0}')
  turns=$(grep -c -E "full window|behind the refusal" $r/driver.log)
  first=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold")|.start' $r/meter.jsonl | head -1)
  last=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold" and .status!=200)|.start' $r/meter.jsonl | tail -1)
  lift=$(grep " lift:" $r/driver.log | sed -E 's/.* ([0-9T:.-]+Z) lift.*/\1/')
  firstok=$(jq -r 'select(.seq>0 and .purpose=="history_summarizer_fold" and .status==200)|.start' $r/meter.jsonl | head -1)
  told=$(grep -c -E '"method":"notify"|tui.toast.show' $r/notices.jsonl 2>/dev/null)
  printf "%-14s refused %3d (%8d B) answered %d; turns %3d, 2.5 s or longer %3d; first %s last-refused %s lift %s first-answered %s; notices %s; %s\n" $r $refused $bytes $ok $turns $slow "${first:11:8}" "${last:11:8}" "${lift:11:8}" "${firstok:11:8}" "$told" "$(grep -o 'EXIT [0-9]*' $r/driver.out)"
done
