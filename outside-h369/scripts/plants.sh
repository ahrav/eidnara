#!/bin/bash
S=$1
"$S/plant.sh" "$S" /home/tsw/research/outside/plants/p1-read-ignores-revision.patch plant-p1
"$S/plant.sh" "$S" /home/tsw/research/outside/plants/p2-replaces-dropped.patch plant-p2
# the tip's build again
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout
{
  cargo +1.98 build -p daemon --bin eidnara-host --locked 2>&1 | tail -2
  cargo +1.98 build --locked -p portable-conformance --example resumed_task 2>&1 | tail -2
} > "$S/logs/after-plants.log" 2>&1
echo done > "$S/logs/plants.done"
