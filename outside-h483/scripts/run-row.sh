#!/usr/bin/env bash
# Outside seat h483: run one registry row's command, keep its output, and write one line of the result table.
# usage: run-row.sh <row id> <command...>
# The command runs in the checkout's root unless ROW_CWD names another directory.
set -u
OUT="${ROW_OUT:-$HOME/research/outside/rows}"
mkdir -p "$OUT"
id="$1"; shift
cd "${ROW_CWD:-/data/tsw/checkout}" || exit 2
export PATH=/opt/node/line-24/bin:$PATH
start=$(date +%s.%N)
"$@" > "$OUT/$id.log" 2>&1
status=$?
end=$(date +%s.%N)
secs=$(awk -v a="$start" -v b="$end" 'BEGIN{printf "%.1f", b-a}')
# cargo test: "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out"
passed=$(grep -ho '[0-9]* passed' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
failed=$(grep -ho '[0-9]* failed' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
ignored=$(grep -ho '[0-9]* ignored' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
# bun test: " 3 pass", " 1 skip", " 0 fail"
bpass=$(grep -hoE '^ *[0-9]+ pass$' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
bskip=$(grep -hoE '^ *[0-9]+ skip$' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
bfail=$(grep -hoE '^ *[0-9]+ fail$' "$OUT/$id.log" | awk '{s+=$1} END{print s+0}')
printf '%s\t%s\t%s\tcargo:passed=%s,failed=%s,ignored=%s\tbun:pass=%s,skip=%s,fail=%s\t%s\n' \
  "$id" "$status" "$secs" "$passed" "$failed" "$ignored" "$bpass" "$bskip" "$bfail" "$*" >> "$OUT/results.tsv"
tail -n 3 "$OUT/$id.log" | cut -c1-200
echo "[$id] status=$status secs=$secs"
