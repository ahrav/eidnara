#!/bin/sh
# Seat h213: the change from 200,000 to 32,000 tokens at turn 40 with a summarizer that takes 5 and 20 seconds a
# call, 60 turns. The bundles under packages/*/dist decide the build; the name's first word says which it is.
#   sh research-outside/h213-switch/run-slow-cells.sh <build word> <runs dir> <scratch for temporaries>
build="$1"; runs="$2"; scratch="$3"
mkdir -p "$runs" "$scratch"
for cell in opencode:5 opencode:20 pi:5 pi:20; do
  harness="${cell%%:*}"; seconds="${cell##*:}"
  name="$build-$harness-200-32-slow$seconds"
  ( TMPDIR="$scratch" timeout 2400 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan 0:A/m200,40:A/m32 \
      --turns 60 --summary-seconds "$seconds" --name "$name" --out "$runs/$name" > "$runs/$name.log" 2>&1; echo "$name exit $?" ) &
done
wait
