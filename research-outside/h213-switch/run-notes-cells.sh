#!/bin/sh
# Seat h213: sessions in which the agent writes ten notes (turns 3 to 12) ahead of the switches.
#   sh research-outside/h213-switch/run-notes-cells.sh <build word> <runs dir> <scratch for temporaries>
build="$1"; runs="$2"; scratch="$3"
mkdir -p "$runs" "$scratch"
for cell in pi:200-32-200:0:A/m200,40:A/m32,80:A/m200 pi:32-200-32:0:A/m32,40:A/m200,80:A/m32 opencode:200-32-200:0:A/m200,40:A/m32,80:A/m200 opencode:32-200-32:0:A/m32,40:A/m200,80:A/m32; do
  harness="${cell%%:*}"; rest="${cell#*:}"; short="${rest%%:*}"; plan="${rest#*:}"
  name="$build-$harness-$short-notes"
  ( TMPDIR="$scratch" timeout 1500 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan "$plan" --notes 10 \
      --name "$name" --out "$runs/$name" > "$runs/$name.log" 2>&1; echo "$name exit $?" ) &
done
wait
