#!/bin/sh
# Seat h403: a cell's outcome as one line, to hold two runs of a cell against each other: every request at the
# supplier by purpose and outcome with its time in tenths of a second, the process's exit, and the last reading of
# the harness's account and of the product's.
#   RUNS=<dir> outside/h403-ergonomics/sig.sh <cell>...
for c in "$@"; do
    d=$RUNS/$c
    calls=$(jq -r 'select(.outcome!="arrived" and .outcome!="listening") | [.purpose, .outcome, ((.ms // 0) / 1000 | floor)] | join(":")' "$d/meter.jsonl" 2> /dev/null | sed 's/harness_turn/turn/; s/capture_extraction/extraction/; s/history_summarizer_fold/summary/; s/context_researcher/researcher/; s/cut_by_caller_before_answer/cut/' | tr '\n' ' ')
    exit=$(jq -c 'select(.dir=="exit") | .rec.code' "$d/rpc.jsonl" 2> /dev/null | tr '\n' ' ')
    acct=$(jq -c '[.tokens.input, .tokens.output]' "$d/stats-later.json" 2> /dev/null)
    [ -z "$acct" ] && acct=$(jq -c '[.tokens.input, .tokens.output]' "$d/books-later.own.json" 2> /dev/null)
    own=$(grep -h -E '^- (Summaries|Reading|Sorting)' "$d"/status-later.txt 2> /dev/null | sed 's/, with the model.s reasoning//; s/, as reported by harnesses, for the whole project//; s/ of this session//' | tr '\n' ' ')
    printf '%s | %s| exit %s| harness %s | %s\n' "$c" "$calls" "${exit:--}" "${acct:--}" "$own"
done
