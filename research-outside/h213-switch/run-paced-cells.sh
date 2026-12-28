#!/bin/sh
# Seat h213: the change from 200,000 to 32,000 tokens at turn 40 with a summarizer of 20 seconds a call and a
# person's pause of 15 seconds ahead of each turn behind the switch, 60 turns.
#   sh research-outside/h213-switch/run-paced-cells.sh <build word> <runs dir> <scratch for temporaries>
build="$1"; runs="$2"; scratch="$3"
mkdir -p "$runs" "$scratch"
for harness in opencode pi; do
  name="$build-$harness-200-32-slow20-paced15"
  ( TMPDIR="$scratch" timeout 2400 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan 0:A/m200,40:A/m32 \
      --turns 60 --summary-seconds 20 --pause-from 40 --pause-seconds 15 --name "$name" --out "$runs/$name" > "$runs/$name.log" 2>&1; echo "$name exit $?" ) &
done
wait
