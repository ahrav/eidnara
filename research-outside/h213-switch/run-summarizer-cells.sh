#!/bin/sh
# Seat h213: the cells in which the summarizer's model changes under an open session of one model (A/m32).
#   sh research-outside/h213-switch/run-summarizer-cells.sh <runs dir> <scratch for temporaries>
# Run from the repository's root with /opt/node/line-24/bin first on PATH.
runs="$1"; scratch="$2"
mkdir -p "$runs" "$scratch"
unset_plan='40:{"plugin":{"model":null},"daemon":{"module_model":null}};80:{"plugin":{"model":"fixture/deterministic"},"daemon":{"module_model":"fixture/deterministic"}}'
other_plan='40:{"plugin":{"model":"anthropic/other-model"},"daemon":{"module_model":"anthropic/other-model"}};80:{"plugin":{"model":"fixture/deterministic"},"daemon":{"module_model":"fixture/deterministic"}}'
for harness in pi opencode; do
  for cell in unset other refuse; do
    name="$harness-summarizer-$cell"
    case "$cell" in
      unset) set -- --config-plan "$unset_plan" ;;
      other) set -- --config-plan "$other_plan" ;;
      refuse) set -- --refuse-from 40 --refuse-until 80 ;;
    esac
    ( TMPDIR="$scratch" timeout 1500 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan 0:A/m32 \
        --name "$name" --out "$runs/$name" "$@" > "$runs/$name.log" 2>&1; echo "$name exit $?" ) &
  done
done
wait
