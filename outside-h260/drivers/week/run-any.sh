#!/bin/bash
# run.sh ROOT [NAME=VALUE ...]: seat h203's driver on a root of its own, in the background; its log is ROOT.log.
ROOT=$1; shift
mkdir -p "$ROOT"
env -i bash -c '. /home/tsw/research/outside/h260/week/env.sh && export H203_ROOT="$0" "$@" && cd /data/tsw/checkout/packages/e2e-tests && exec bun /home/tsw/research/outside/h260/week/week-any.ts' "$ROOT" "$@" > "$ROOT.log" 2>&1 &
echo $! > "$ROOT.pid"
