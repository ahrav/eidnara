#!/bin/sh
# Seat h484: the tool mode of the prototype's build behind a recorder of its lines: what the harness sends the server
# (in.jsonl), what the server answers (out.jsonl) and the server's log (err.log), under the directory that
# H484_WIRE names, or wire/. No product code.
W=/data/tsw/tmp/h484.vQjcgy/${H484_WIRE:-wire}
mkdir -p "$W"
tee -a "$W/in.jsonl" | /data/tsw/tmp/h484.vQjcgy/bin/${H484_BIN:-eidnara-host-p4} "$@" 2>> "$W/err.log" | tee -a "$W/out.jsonl"
