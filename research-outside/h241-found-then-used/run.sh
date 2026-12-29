#!/bin/bash
# run.sh SCRIPT ROOT [NAME=VALUE ...]: one of the seat's scripts on a root of its own, in the background; its log is ROOT.SCRIPT.log.
SCRIPT=$1; ROOT=$2; shift 2
mkdir -p "$ROOT"
env -i bash -c '. /data/tsw/checkout/research-outside/h241-found-then-used/env.sh && export H241_ROOT="$0" H241_INST="${H241_INST:-/data/tsw/tmp/h241.cz1xva/inst}" "$@" && cd /data/tsw/checkout/packages/e2e-tests && exec bun /data/tsw/checkout/research-outside/h241-found-then-used/'"$SCRIPT"'.ts' "$ROOT" "$@" > "$ROOT.$SCRIPT.log" 2>&1 &
echo $! > "$ROOT.$SCRIPT.pid"
