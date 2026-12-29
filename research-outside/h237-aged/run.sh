#!/bin/bash
# run.sh SCRIPT ROOT [NAME=VALUE ...]: one of the seat's scripts on a root of its own, in the background; its log is ROOT.SCRIPT.log.
SCRIPT=$1; ROOT=$2; shift 2
mkdir -p "$ROOT"
env -i bash -c '. /data/tsw/tmp/h237.JhPbFZ/env.sh && export H237_ROOT="$0" H237_INST="${H237_INST:-/data/tsw/tmp/h237.JhPbFZ/inst}" "$@" && cd /data/tsw/checkout/packages/e2e-tests && exec bun /data/tsw/checkout/research-outside/h237-aged/'"$SCRIPT"'.ts' "$ROOT" "$@" > "$ROOT.$SCRIPT.log" 2>&1 &
echo $! > "$ROOT.$SCRIPT.pid"
