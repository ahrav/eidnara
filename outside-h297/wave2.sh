#!/bin/bash
# Seat h297, wave 2: slow answers under and over each deadline (own calls, one purpose a cell), and every call refused
# (the person's turns as well) on a short day.
cd /data/tsw/checkout || exit 1
REV='{"memory_reviewer":{"enabled":true}}'
COMMON=(--day100 --review --config-extra "$REV" --think-ms 1500 --wait-ms 20000)
port=43000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  for cell in capture_extraction:85000:x85 capture_extraction:95000:x95 judging_run_sorting:85000:j85 judging_run_sorting:95000:j95 session_review:85000:r85 session_review:95000:r95 context_researcher:25000:a25 context_researcher:35000:a35; do
    IFS=: read -r purpose ms tag <<< "$cell"
    outside-h297/launch.sh $h $p-slow-$tag $port "${COMMON[@]}" --refuse-kind slow --refuse-only $purpose --refuse-ms $ms --end-sleep-ms 120000; next
  done
  for cell in history_summarizer_fold:595000:f595 history_summarizer_fold:605000:f605; do
    IFS=: read -r purpose ms tag <<< "$cell"
    outside-h297/launch.sh $h $p-slow-$tag $port "${COMMON[@]}" --refuse-kind slow --refuse-only $purpose --refuse-ms $ms --end-sleep-ms 700000; next
  done
  for n in sb1 sb2; do outside-h297/launch.sh $h $p-$n $port --day100 --short --review --config-extra "$REV" --think-ms 1500; next; done
  for k in 429 429ra 503 401 404 quota stall nojson; do
    outside-h297/launch.sh $h $p-all-$k $port "${COMMON[@]}" --short --turn-cap-ms 60000 --refuse-kind $k --retry-after 30 --refuse-scope all; next
  done
done
date -u
