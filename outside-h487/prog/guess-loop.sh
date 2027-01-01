#!/bin/bash
# Seat h487: the trial started again behind each refusal of `permissions.tools`, with one more means' tools stated.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h487.LmQW
cd /data/tsw/checkout/packages/e2e-tests || exit 1
for n in 1 2 3; do
  echo "g$n start $(date -u +%T)"
  XDG_CACHE_HOME=$S/cache NO_PROXY=127.0.0.1,localhost no_proxy=127.0.0.1,localhost H487_TRUTH=$S/in-g$n/truth.json \
    timeout 1500 bun $S/prog/run-compare.ts /data/tsw/checkout --harnesses harnesses/opencode.json \
    --workflow $S/in-g$n/workflow.json --inputs $S/in-g$n/inputs.json --labels $S/in-g$n/labels.json --out $S/rg$n 2>&1 | grep -v '^\s*$' | tail -3
  echo "g$n exit ${PIPESTATUS[0]} end $(date -u +%T)"
  ls $S/rg$n/records | tr '\n' ' '; echo
  rm -rf $S/rg$n/arms
done
