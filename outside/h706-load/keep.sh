#!/bin/bash
# Seat h706: copy the small records of the runs into the research directory that the campaign keeps.
S=/data/tsw/tmp/h706.1jT5yo; R=~/research/outside/h706
mkdir -p "$R/out" "$R/scripts" "$R/bun-src"
cp -f "$S"/s/*.ts "$S"/s/*.sh "$S"/s/*.c "$S"/s/*.patch "$S"/s/*.txt "$R/scripts/" 2>/dev/null
cp -f "$S"/bun-src/napi.zig "$R/bun-src/napi-bun-v1.3.14.zig" 2>/dev/null
cp -f "$S"/bun-src/napi-1.3.13.zig "$R/bun-src/napi-bun-v1.3.13.zig" 2>/dev/null
cp -f "$S"/bun-src/napi_body.rs.144 "$R/bun-src/napi_body-bun-v1.4.4.rs" 2>/dev/null
for d in "$S"/out/*/; do
  n=$(basename "$d"); mkdir -p "$R/out/$n"
  for f in summary.json anomalies.jsonl events.jsonl stops.jsonl soak.log started ended daemon-start.json daemon-status-end.json daemon-stop.json timeline.jsonl progress.jsonl w2.strace2 daemon-log-tail.txt; do
    test -f "$d$f" && test "$(stat -c %s "$d$f")" -lt 20000000 && cp -f "$d$f" "$R/out/$n/$f"
  done
done
du -sh "$R" | cut -f1
