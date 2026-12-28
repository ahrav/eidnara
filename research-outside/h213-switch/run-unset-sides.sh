#!/bin/sh
# Seat h213: the unset of the summarizer in one of the two files alone.
runs="$1"; scratch="$2"
for harness in pi opencode; do
  for side in plugin daemon; do
    name="$harness-summarizer-unset-$side"
    if [ "$side" = plugin ]; then plan='40:{"plugin":{"model":null}};80:{"plugin":{"model":"fixture/deterministic"}}'; else plan='40:{"daemon":{"module_model":null}};80:{"daemon":{"module_model":"fixture/deterministic"}}'; fi
    ( TMPDIR="$scratch" timeout 1500 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan 0:A/m32 --name "$name" --out "$runs/$name" --config-plan "$plan" > "$runs/$name.log" 2>&1; echo "$name exit $?" ) &
  done
done
wait
