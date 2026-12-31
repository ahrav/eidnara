#!/bin/bash
# batch6.sh: the tree's own tests of the lexical lane and of the route with the one-line trial (the lane keeps every
# ranked match up to its rank budget).
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
timeout 1500 cargo test --release --locked -p retrieval --no-fail-fast > $S/runs/trial-retrieval-tests.log 2>&1
echo "exit=$?" >> $S/runs/trial-retrieval-tests.log
timeout 1500 cargo test --release --locked -p daemon --test query_route --test query_route_compressed --test query_route_exact --test query_route_handler --no-fail-fast > $S/runs/trial-route-tests.log 2>&1
echo "exit=$?" >> $S/runs/trial-route-tests.log
echo done
