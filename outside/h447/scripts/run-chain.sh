#!/bin/bash
# Seat h447's last measurements, one behind another with nothing else running: the walk on the final build, then the costs.
S=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout || exit 1
cargo build -p daemon --bin eidnara-host --locked > "$S/chain-build.log" 2>&1
cargo build --locked -p portable-conformance --example resumed_task >> "$S/chain-build.log" 2>&1
"$S/run-walk.sh" 3
"$S/run-cost.sh" 2
H447_FILL=4000 H447_TURNS=10 H447_WAIT_MS=20000 "$S/run-one.sh" parts-4000-wait the_parts_of_a_find_of_a_mark_by_project_size
echo done > "$S/chain.done"
