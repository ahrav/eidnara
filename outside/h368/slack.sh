#!/bin/sh
# Per run: the calls that state a deadline of the contract's range and were answered, the largest share of a
# deadline that one of them took, the call that took it, and the run's wall time.
for f in "$@"; do
  label=$(basename "$f" .answers.jsonl)
  wall=$(grep -o 'wall_ms=[0-9]*' "${f%.answers.jsonl}.line" | cut -d= -f2)
  counts=$(grep -o 'pass=[0-9]* fail=[0-9]*' "${f%.answers.jsonl}.line")
  jq -r 'select(.deadline_ms != null and .deadline_ms >= 1 and .deadline_ms <= 5000 and (.answer.provider_error|not)) | [(.elapsed_us/(.deadline_ms*1000)), .elapsed_us, .deadline_ms, .call, .n, (.case[0:44])] | @tsv' "$f" |
    sort -g | awk -F'\t' -v label="$label" -v wall="$wall" -v counts="$counts" '{a[NR]=$1; last=$0} END {split(last, l, "\t"); printf "%s\t%s\twall_ms=%s\tn=%d\tmedian=%.4f\tp99=%.4f\tmax=%.4f\t(%d us of %d ms, %s %s of: %s)\n", label, counts, wall, NR, a[int((NR+1)/2)], a[int(NR*0.99)], a[NR], l[2], l[3], l[4], l[5], l[6]}'
done
