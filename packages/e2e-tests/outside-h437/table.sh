#!/bin/sh
# table.sh <dir>: one line an arm of every run under <dir> that has ended, from its lag.json and its scores.json.
S=${1:?the directory that holds the runs}
printf 'run\tharness\tworkflow\twait\tpace_ms\tgap_ms\tdelay_ms\tage\tmeans\tcorrect\tmissed\tstale\tlost_capture\tstale_entered_capture\tlat_p50\tlat_p95\twait_p50\twait_max\tprocessor_ms\tproduct_calls_rows\n'
for d in "$S"/*/; do
  r=$(basename "$d")
  [ -f "$d/lag.json" ] && [ -f "$d/scores.json" ] || continue
  jq -r --arg r "$r" --slurpfile s "$d/scores.json" '
    .given as $g | .arms[] | . as $a |
    ($s[0].scores[] | select(.age == $a.age and .means == $a.means)) as $sc |
    ([$a.waits[].wait_ms] | sort) as $w |
    [$r, ($g.harness // "opencode"), $g.workflow, $g.wait, $g.pace_ms, $g.gap_ms, $g.product_delay_ms, $a.age, $a.means,
     "\($sc.correctness.numerator)/\($sc.correctness.denominator)",
     "\($sc.missed_evidence.numerator)/\($sc.missed_evidence.denominator)",
     "\($sc.stale_answers.numerator)/\($sc.stale_answers.denominator)",
     $sc.lost.capture, $sc.replaced_entered.capture,
     $sc.latency.percentiles[0].value, $sc.latency.percentiles[1].value,
     $w[($w|length)/2|floor], $w[-1],
     ($sc.index_upkeep | if type == "object" and has("index") then .index.processor_ms else "-" end),
     ($sc.index_upkeep | if type == "object" and has("index") then .index.product_calls else "-" end)] | @tsv' "$d/lag.json"
done
